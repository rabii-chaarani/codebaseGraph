pub(crate) mod association;
pub(crate) mod bootstrap;
pub(crate) mod engine;
pub(crate) mod generations_engine;
pub(crate) mod guard;
pub(crate) mod staging;
pub(crate) mod stream;
mod tables;

mod budget;

fn optional_control<T>(
    result: Result<T, crate::storage::locks::FixedControlError>,
) -> Result<Option<T>, crate::storage::locks::FixedControlError> {
    use crate::storage::locks::FixedControlError;
    match result {
        Ok(file) => Ok(Some(file)),
        Err(FixedControlError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}
