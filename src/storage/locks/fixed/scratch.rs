use super::FixedControlError;
use crate::storage::maintenance_budget;

/// The caller reserves this fixed native-path/metadata floor in the SAME pool
/// as its preparation buffers, before constructing the scratch. No PathBuf,
/// CString, wide Vec, formatted path/error or growable collection is created.
pub(crate) struct FixedControlScratch {
    pub(in crate::storage::locks) path: maintenance_budget::MemoryBox<FixedControlPath>,
}
#[cfg(unix)]
type FixedControlPath = [u8; libc::PATH_MAX as usize];
#[cfg(windows)]
type FixedControlPath = [u16; 32768];
impl FixedControlScratch {
    pub(crate) fn required_bytes() -> usize {
        std::mem::size_of::<Self>() + std::mem::size_of::<FixedControlPath>() + 4096
    }
    pub(crate) fn new(
        reservation: maintenance_budget::MemoryReservation,
    ) -> Result<Self, FixedControlError> {
        if reservation.remaining() < Self::required_bytes() {
            return Err(FixedControlError::Resource(
                maintenance_budget::ResourceLimit::CeilingExceeded,
            ));
        }
        let mut path =
            maintenance_budget::MemoryBox::<FixedControlPath>::new_uninit_reserved(reservation)
                .map_err(FixedControlError::Resource)?;
        // SAFETY: the exact aligned allocation is uniquely owned, and every
        // element of either native character array accepts the all-zero value.
        // Initialize in place so Windows never copies a 64 KiB temporary.
        unsafe { path.as_mut_ptr().write_bytes(0, 1) };
        Ok(Self {
            // SAFETY: every element was initialized above; ownership transfers once.
            path: unsafe { path.assume_init() },
        })
    }
}
