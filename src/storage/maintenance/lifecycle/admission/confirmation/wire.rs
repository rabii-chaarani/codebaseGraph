mod decode;
mod encode;
mod words;

use super::super::{invalid, AdmissionError, Problem};
use super::{LegacyConfirmationSource, LegacyConfirmationVersion};
use crate::storage::locks::{FileIdentity, FixedFileStamp};

const MAGIC: &[u8; 8] = b"CGSCON01";
const DIGEST_OFFSET: usize = 480;
