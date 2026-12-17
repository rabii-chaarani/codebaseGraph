mod rewrite;
mod tools;
use crate::macos::dependencies::original_openssl_dependencies;
use rewrite::{binary, libraries};
use std::path::Path;

pub(super) fn apply(graph: &Path, wiki: &Path, ssl: &Path, crypto: &Path) -> Result<(), String> {
    let graph_dependencies = original_openssl_dependencies(graph, true)?;
    let wiki_dependencies = original_openssl_dependencies(wiki, true)?;
    let ssl_dependencies = original_openssl_dependencies(ssl, false)?;
    let crypto_dependencies = original_openssl_dependencies(crypto, false)?;
    if !crypto_dependencies.is_empty() {
        return Err(format!(
            "OpenSSL crypto library has unexpected non-system dependencies: {crypto_dependencies:?}"
        ));
    }

    binary(graph, graph_dependencies)?;
    binary(wiki, wiki_dependencies)?;
    libraries(ssl, crypto, ssl_dependencies)
}
