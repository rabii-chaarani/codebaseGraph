# D07 decision

The maintainer delegated technical approvals to Engineering Decisions and
ordered reviewed issue PRs to staging with hosted CI required for main.
[COD-159 decision](https://linear.app/codebasegraph/issue/COD-159#comment-a6ff8d80-78b9-4ef4-bd2f-be62ff71d5c0)
records engineering_decisions_d07 approval for R7/A7 only as defined in
[adapters.md](https://github.com/rabii-chaarani/codebaseGraph/blob/dbe164675282426f1069cc98cf17dea84f980614/docs/specs/CBG-TREE-01/adapters.md)
at dbe164675282426f1069cc98cf17dea84f980614, plus src/api/cancel.rs solely
for internal request-scoped token access. Verify propagation and isolation.
Preserve controls, ownership and all stated gates. Any aggregate drift
requires per-file justification. D08 switches unconditionally, D09 removes
selection before promotion. No live changes or release.

The same delegate approved an additive isolation fix for mixed coordinator
processes. Select protocol 2 in v6 and 1 otherwise at state and wire boundaries
in src/coordinator.rs and src/coordinator/{owner/endpoint,state,server/request,transport/request}.rs.
Permit import-only cleanup in src/coordinator/{server,transport}.rs.
Preserve framing, admission, retries, shared lock and lifecycle. Verify with
tests/syntax_api.rs that a conflicting client fails without takeover or
downgrade and the original owner stays usable with unchanged state.

Engineering Decisions also approved src/api/graph_read/session/{watch.rs,watch/native.rs}
and src/api/graph_read/offline/search.rs to reuse the worker peer and deadline
budget for syntax cancellation, including between files. Preserve scoped
poller lifetime, restore the token, retain legacy timeouts and verify
in-flight cancellation and subsequent request isolation.

Both reviewers confirmed that legal results can exceed the coordinator
frame. Engineering Decisions approved a 4 MiB inclusive compact structured
payload cap, response_too_large on overflow and compact block output in
src/api/syntax.rs. Preserve framing. Reject legacy typed health before any
confirmation or maintenance in src/api/core/completion.rs. Validate explicit
database and manifest overrides even for repository-independent catalogs.
