use std::path::Path;

use crate::storage::locks::{FileIdentity, FixedControlError};
use crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace;

use super::super::super::errors::fixed_invalid;
use super::{Intent, RemovalSpec, Site};

mod verify;

pub(super) fn spec(
    root: &Path,
    site: &Site<'_>,
    reference: (FileIdentity, FileIdentity, [u8; 32], FileIdentity),
    startup: FileIdentity,
    terminal: Option<&PreparedTerminalWorkspace>,
) -> Result<Intent, FixedControlError> {
    let terminal = terminal.ok_or_else(fixed_invalid)?;
    let scope = verify::binding(terminal, root, site.identity, reference, startup)?;
    let mut encoded_name = [0; 255];
    encoded_name[..site.name.len()].copy_from_slice(site.name);
    let spec = RemovalSpec {
        kind: scope.kind,
        root: scope.root,
        parent: site.identity,
        nonce: scope.nonce,
        parent_path: site.path_digest,
        name: encoded_name,
        name_len: site.name.len() as u8,
        source_epoch: terminal.source_epoch(),
        admission_epoch: terminal.admission_epoch(),
        scope_digest: terminal.scope_digest(),
        present: 0,
        entries: [FileIdentity::from_fixed_words(0, 0); 16],
        directory_nonces: scope.directories.map(|x| x.map_or([0; 32], |x| x.1)),
        entry_digests: [[0; 32]; 16],
    };
    Ok(Intent::initial(spec, scope))
}
