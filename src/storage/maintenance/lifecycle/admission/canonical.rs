mod acquire;
mod prepare;

pub(crate) use acquire::with_prepared_canonical;
pub(crate) use prepare::prepare_canonical;
