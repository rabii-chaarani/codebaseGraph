# zstd-native 0.1.2 source

This directory contains the Rust source and BSD-3-Clause license from the
`zstd-native` 0.1.2 crate archive. The published archive SHA-256 is
`e0e4ce426b3d029f8360d36e07399180b1249ff017ed8a97ee031207e80df43f`.

The source is compiled as a private module of codebase-graph so the audited
decoder change is also present in packaged downstream builds. The initial
import changes `crate::` paths to the containing module, removes crate-root
attributes, desugars Rust 2024 let chains for this package's 2021 edition,
and fixes the upstream default `std`/non-`portable` compilation settings.
The next commit adds the strict frame-window check in the decoder. See
`docs/specs/CBG-TREE-01/codec-window-proposal.md` for the rationale and
acceptance evidence.
