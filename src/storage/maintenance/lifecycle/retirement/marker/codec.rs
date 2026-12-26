mod checksum;
pub(in crate::storage::maintenance::lifecycle::retirement) mod header;
mod identity;
pub(in crate::storage::maintenance::lifecycle::retirement) mod record;

use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::retirement::BLOCK;
