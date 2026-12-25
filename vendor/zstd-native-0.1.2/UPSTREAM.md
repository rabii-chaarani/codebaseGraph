# zstd-native 0.1.2 source

This directory contains the Rust source and BSD-3-Clause license from the
`zstd-native` 0.1.2 crate archive. The published archive SHA-256 is
`e0e4ce426b3d029f8360d36e07399180b1249ff017ed8a97ee031207e80df43f`.

The source is compiled as a private module of codebase-graph so the audited
decoder change is also present in packaged downstream builds. The initial
import changes `crate::` paths to the containing module, removes crate-root
attributes, desugars Rust 2024 let chains for this package's 2021 edition,
and fixes the upstream default `std`/non-`portable` compilation settings.
The next commit adds the strict frame-window check in the decoder. Because
the private module retains upstream exports unused by this product, the
declaration limits dead-code, unused-import and an unchanged upstream Clippy
warning to this module. File-local allowances for `non_minimal_cfg` keep the
constant `std` and `portable` branches under strict workspace Clippy without
changing their behavior. Rustfmt skips the imported source so its existing
layout remains reviewable.

The two `.zst` fixtures under `src/fixtures` are deterministic three-block
frames generated with libzstd 1.5.7 `ZSTD_compressSequences`, then given a
1,024-byte declared window. `at_window.zst` matches at exactly 1,024 bytes
(SHA-256 `9203ca6dd10f965c13037db01a05b9cbf6397e26cb46f64009e72f0f962d55fd`);
`over_window.zst` matches at 1,500 bytes
(SHA-256 `2bd10a1b4542b224cf2486a5837f367bdb923defbf36a649488e33e91e1e661e`).
The exact commands and sequences are retained in the COD-155 evidence. See
`docs/specs/CBG-TREE-01/codec-window-proposal.md` for the rationale.
