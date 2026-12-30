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
declaration limits dead-code and unused-import warnings to this module.
File-local allowances for `non_minimal_cfg` keep the
constant `std` and `portable` branches under strict workspace Clippy without
changing their behavior. Rustfmt skips the imported source so its existing
layout remains reviewable.

The upstream's 18 standalone `zstd_native` code examples remain in place as
reference code fences. This private module has no externally linkable
`zstd_native` crate for Rustdoc to use. The imported unit tests remain
executable, and the product's doctest gate still runs.

The two backend `.zst` fixtures under `src/fixtures` are deterministic three-block
frames generated with libzstd 1.5.7 `ZSTD_compressSequences`, then given a
1,024-byte declared window. `at_window.zst` matches at exactly 1,024 bytes
(SHA-256 `9203ca6dd10f965c13037db01a05b9cbf6397e26cb46f64009e72f0f962d55fd`);
`over_window.zst` matches at 1,500 bytes
(SHA-256 `2bd10a1b4542b224cf2486a5837f367bdb923defbf36a649488e33e91e1e661e`).
`valid_tree_over_window.zst` holds a valid 2,508-byte CBGT payload from a
906-byte Rust source. Its 161-byte match resolves to offset 2,096; the
1,024-byte advertised window makes it invalid. The fixture's SHA-256 is
`098a86c30f98f6b8edf06f099c2191dfb60a13441494661a39a555560be4f919`.
The exact commands and sequences are retained in the COD-155 evidence. See
`docs/specs/CBG-TREE-01/codec-window-proposal.md` for the rationale.

The main port removes the redundant module-local `extern crate alloc;`.
The containing crate imports alloc at its root for the encoder and decoder.

The row match finder uses a deterministic lookup seed. In enc/{fast,lazy,
compress,cdict,row}.rs, upstream hash_salt and hash_salt_entropy are named
row_hash_seed and row_hash_accumulator. The advance/clear methods use
row_seed, hash_salted and hash_salted_at become seeded_hash and
seeded_hash_at, and the local salt arguments are called seed. The original
comments retain the upstream terms. Dictionary lookup still uses zero.
