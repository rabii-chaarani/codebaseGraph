use super::*;
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

pub(crate) fn exchange(
    options: &McpServeOptions,
    messages: &[Value],
    retry: fn(&Value, &Value) -> bool,
) -> Vec<Value> {
    let server = GraphServer::start(options.clone()).unwrap();
    Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let (client, stream) = tokio::io::duplex(65536);
            let worker = tokio::spawn(server.run(tokio::io::split(stream)));
            let (input, mut output) = tokio::io::split(client);
            let mut lines = BufReader::new(input).lines();
            let mut replies = vec![];
            tokio::time::timeout(std::time::Duration::from_secs(30), async {
                for request in messages {
                    loop {
                        output
                            .write_all(format!("{request}\n").as_bytes())
                            .await
                            .unwrap();
                        if request.get("id").is_none() {
                            break;
                        }
                        let line = lines.next_line().await.unwrap().unwrap();
                        let response: Value = serde_json::from_str(&line).unwrap();
                        assert_eq!(response["id"], request["id"], "{response}");
                        if !retry(request, &response) {
                            replies.push(response);
                            break;
                        }
                    }
                }
                output.shutdown().await.unwrap();
                worker.await.unwrap().unwrap();
            })
            .await
            .unwrap();
            replies
        })
}
