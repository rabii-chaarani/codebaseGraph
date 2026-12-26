use super::*;
pub(super) fn encode(connector: &ConnectorRecord) -> Result<Vec<u8>, NativeError> {
    encode_output(|writer| {
        write_csv_field(writer, &connector.from_id)?;
        writer.write_all(b",")?;
        write_csv_field(writer, &connector.to_id)?;
        writer.write_all(b",")?;
        write_csv_field(writer, &connector.role)?;
        writer.write_all(b"\r\n")
    })
}
