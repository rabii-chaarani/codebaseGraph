mod acquire;
mod prepare;
mod view;

pub(crate) use acquire::with_prepared_canonical;
pub(crate) use prepare::prepare_canonical;
