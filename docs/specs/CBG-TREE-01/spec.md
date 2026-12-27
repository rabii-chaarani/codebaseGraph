# CBG-TREE-01 · CodebaseGraph 6.0

Revision 1.1 proposal · [COD-152](https://linear.app/codebasegraph/issue/COD-152) · main-based implementation requested · qualification open.
The maintainer owns aggregate acceptance, migration policy and release.
The [execution brief](execution.md) pins the baseline and responsibilities.
The [test inventory](tests.md) and [measurements](baseline.md) track evidence separately.
The [historical D01 approval](https://github.com/rabii-chaarani/codebaseGraph/blob/70048a8310b085229bc80a3e6bb054584d42d6f4/docs/specs/CBG-TREE-01/approval.md) binds old `dev` and does not approve this revision. The maintainer later clarified that “new implementation” means exclusively AST-graph-based codebase search and authorized reviewed delivery directly to `main`. A separate approval record must bind the full Git SHA of this main-based revision before dependent implementation.

## Outcome

Index Tree-sitter syntax once per file. Navigate the indexed snapshot offline.
Execute native patterns against matching source bytes. Eliminate the semantic
ontology, database materialization, Cypher and separate parsing cache in 6.0.
The former syntax projection stored repeated text, row IDs and relationships.
The 5.2.0 Cloud graph attributed 268,906 distinct 4 KiB pages to
SyntaxCapture, SyntaxChild and their two connector tables including indexes.
That observation does not predict savings on the new main-based implementation.

## Contract and acceptance

Each row is a separate reviewed delivery to main. Numbers map requirements, tests and
owners in [the brief](execution.md). A successful trial on a small repository
is insufficient for release. Only A1 is exercised by the contract PR.

| ID | Required behavior | Observable acceptance |
| --- | --- | --- |
| R1 / A1 | Pin source, migration, interfaces, tests and independent controls before coding. | Reproduce an unchanged cold build and one-file edit. Record initial, high-water and final bytes, time, reuse and baseline failures. Inspect main drift. |
| R2 / A2 | Walk native trees iteratively using the grammar registry. Keep the root and every named node, grammar kind, original child position, field, nearest named parent, source span and parse diagnostics. | Differential traversal of every supported grammar, JSX and TSX included. Compare exact order and fields, anonymous siblings, Unicode, CRLF, empty files, deep nesting, missing tokens and malformed input. No capture mapping prerequisite. |
| R3 / A3 | Use one versioned binary tree per artifact, with bounded decoding, checksums and independent Zstandard level 3 frames. | Repeated and parallel builds give identical bytes. Round-trip all A2 cases. Reject overflow, invalid ranges, truncated or trailing data, bad checksums, unknown formats and invalid topology before exposure. |
| R4 / A4 | Persist immutable generations and content-addressed trees. Reuse unchanged artifacts without parsing. | Cold, edit, rename, deletion, duplicate content, profile change and concurrent build results match clean controls. No-op refresh has zero parses and zero publication writes. Readers retain one generation. |
| R5 / A5 | Support offline keyword, kind, path and label search plus enclosing, parent, ordered child and sibling context. | Disconnect source after indexing. Compare matches, positions, ordering, limits and stale IDs to a direct walk. No source reads or native query execution required. |
| R6 / A6 | Execute native Tree-sitter S-expressions on hash-verified source with the indexed grammar. | Compare patterns, predicates, repeated captures, anonymous tokens and errors against direct QueryCursor. Check stale, missing and unreadable source, eviction, cancellation and deadline handling. No stale matches. |
| R7 / A7 | Expose a single syntax API to Rust, CLI, MCP, hooks and optional wiki context. | Compare typed output and errors across interfaces. Advertise only supported tools. Reject removed options and Cypher. Protocol framing, read admission and watcher ownership survive. |
| R8 / A8 | Rebuild old installations automatically under existing write authority. Publish atomically and preserve the last good generation on failure. | Exercise isolated managed and Direct 4.2.1 and 5.2.0 fixtures, held readers, interruption, ENOSPC, concurrent edits, stale base and restart on both sides of commit. Verify no read-triggered migration or unsafe deletion. |
| R9 / A9 | Remove ontology, Markdown/MDX indexing, semantic/hybrid layers, LadybugDB, database workers, extensions, Cypher and duplicate graph payloads. | Inspect runtime imports, lockfile, packaging, registration, docs, examples, tests and generated installations. No residual producer or fallback. Verify eventual authorized retirement twice. |
| R10 / A10 | Qualify the main-based implementation against matched controls and active platforms. | Publish raw runs, absolute and relative costs, failures and independent correctness/performance reviews. Release remains a separate maintainer decision. |

## Tree and index identity

Reuse the C, C++, CSS, Fortran, Go, HTML, JavaScript (including JSX), Python,
Rust, TypeScript, TSX and WebAssembly Text grammars. Preserve TSX precedence.
Report Markdown and MDX as unsupported for explicit requests and skip them
in discovery. Keep ordinary documentation files on disk untouched.

Use zero-based UTF-8 byte ranges with exclusive ends and one-based lines.
Named nodes use preorder ordinals and subtree end ordinals. Preserve anonymous
missing-token diagnostics separately with parent, kind and position. A
named node under anonymous ancestors keeps its native field and ordinal
alongside its order among retained children. Store missing, error and
contains-error flags. Do not synthesize semantic labels. Intern grammar
kinds, field names, identifier labels and bounded previews. Limit previews
to 160 Unicode scalars, omit whole internal subtrees and never archive
full source as a recovery mechanism.

Bind a tree key to a domain-separated length-prefixed tuple of format,
source SHA-256, language, exact grammar fingerprint and parser options.
Use the repository-relative normalized path plus tree key and preorder
ordinal as the public node identity. A rename can reuse bytes while
invalidating path-bound IDs. Validate node ownership before context reads.
Persist checked unsigned varints for lengths, relative parents, child
counts, offsets and line starts. Authenticate integrity with SHA-256 of
the encoded payload in the generation inventory. Validate the compressed
and decoded size limits before allocating. Never persist Tree-sitter
pointers, native node IDs or explicit child-edge rows.

The generation manifest binds file identities, source hashes, tree receipts,
parser settings, format, file and kind indexes. The tree store is the
only reusable parse payload. Immutable files may be shared across
generations. Reader leases and uncommitted writers protect their references.
Corrupt, missing or incompatible content cannot serve a partial result as
complete. Fail the affected read and rebuild from the source through the
authorized writer. Preserve conflicting or unproven bytes.

## Public interfaces

Retain graph_health, graph_syntax, graph_schema, graph_search, graph_context,
graph_query and graph_query_helpers with grammar-based contracts. Remove
graph_change_impact, graph_architecture_queries and semantic profiles.
Document the major break in Rust exports, CLI arguments, MCP schemas and
agent guidance. Health must identify the format, generation, source
freshness, diagnostics and any pending migration.

Use graph-query --language rust --query '(function_item name: (identifier) @name)'
with the corresponding language and query fields in Rust and MCP.
Allow repository-relative path filtering. Compile against the selected
native grammar. Reject invalid predicates, unsupported directives and
invalid patterns with location information. Apply existing request limits,
a deadline and cancellation during parsing and cursor iteration. Never
treat a match-limit overflow as exhaustive. Filter files conservatively by
grammar and path. A kind filter must never exclude wildcard, anonymous,
negated or alternative patterns incorrectly.

Pin a generation, read each selected source through the confined loader,
hash the same bytes passed to parser and predicates and verify snapshot
identity. Revalidate before reporting complete results. Report unavailable
or changed files explicitly and mark the response incomplete. Never fall
back silently to current content. Bound the native tree LRU by memory,
partition by generation and grammar, and bypass it for oversized trees.
Do not persist a second query database.

Preserve match grouping and native capture order. Order files by canonical
relative path and matches by start byte, end byte, pattern index and
native match sequence. Include path, language, kind, capture, field, byte
and line range and child count. Return stable IDs only for persisted nodes.
Anonymous captures carry spans without an invented persisted node ID.
Structural search orders exact label, prefix and substring matches, then
path and preorder. No call inference, import resolution or impact analysis.

## Automatic replacement and recovery

Install, authorized startup and refresh own migration. Read-only opens
report migration required until a compatible snapshot exists. Never
activate the live workspace during development. A writer must verify
destination ownership, acquire exclusive authority, classify the version,
recover outstanding transactions and check space without credit for
future deletion. Preserve source selection and exclusions. Reparse source
into an isolated generation with fresh format identity. Validate all
receipts, indexes, source hashes and the original base before committing.

Managed storage switches the active pointer last. Direct destinations
keep one publication journal and a validated matched manifest and tree
root reference under their existing locks. Do not overwrite or repurpose
a legacy database as a binary tree. A stale base aborts the candidate.
On failure before commit retain or recover the previous publication.
After the durable commit point finish the complete successor on restart.
Never combine generations. Retire only proven product-owned obsolete
data after all protections clear, through the lifecycle owner. An old
process whose lease cannot be verified prevents destructive retirement.
No broad recursive purge or revival of removed collector controls.

Automatic replacement does not require interactive confirmation.
Report unsupported versions, insufficient space, unsafe ownership or
unavailable sources and leave data recoverable for the next authorized
retry. Rollback uses the previous binary with an intact compatible store
or a clean rebuild at a separate destination. Old binaries must never
consume a 6.0 manifest. No in-place downgrade.

## Qualification targets

On identical frozen inputs and options require at most 1 GiB total
persistent storage and at least 85% lower allocated storage, at least
30% faster cold indexing, at least 50% less additional peak allocation
and warm structural navigation p95 at most 100 ms. Report native-query
cold and warm latency separately. Exclude neither index nor retained
legacy bytes from total state. Report eligible-language and unchanged
whole-repository controls separately so that dropping documents cannot
masquerade as compression. See [measurement protocol](baseline.md).
