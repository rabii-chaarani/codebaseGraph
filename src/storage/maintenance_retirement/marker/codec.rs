mod checksum;
pub(in crate::storage::maintenance_retirement) mod header;
mod identity;
pub(in crate::storage::maintenance_retirement) mod record;

use crate::storage::locks::FileIdentity;
use crate::storage::maintenance_retirement::BLOCK;
