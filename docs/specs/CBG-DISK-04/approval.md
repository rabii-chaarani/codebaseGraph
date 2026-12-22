# CBG-DISK-04 · Backlog validation

On 22 December 2026 the maintainer validated [revision 0.1](https://github.com/rabii-chaarani/codebaseGraph/blob/d0f29e88887cbed0cf71bb77291e6cb3c5e5439b/docs/specs/CBG-DISK-04/spec.md) for the [COD-151 Maintenance backlog issue](https://linear.app/codebasegraph/issue/COD-151).

| Record | Value |
| --- | --- |
| Canonical path | `docs/specs/CBG-DISK-04/spec.md` |
| Approved Git revision | `d0f29e88887cbed0cf71bb77291e6cb3c5e5439b` |
| File SHA-256 | `d7dfbc5c46fa94cbb7addc5c24568de7765b3652316efa83c14fa6e276552c4b` |
| User decision | “Validate the proposed spec” · Codex conversation of 22 December 2026, `call_ec12f875ac7846919b2225ad0389f3e6`, item 0 |
| Scope | Reduce simultaneous disk use during rebuilds, preserve readers and provide an advisory for insufficient space. A real write failure stops candidate publication. |
| Architecture | Scryer `chg-6bnpdz` covers specification work only. |

The specification check matched every requirement to acceptance criteria, checked the source and contract links against baseline `39ecad3eea8b028c2578aea58c63df0eb49b6b33` and verified the remote specification revision. The existing cumulative spill and memory counters cannot establish a disk peak. A measured rebuild and fault-injection evidence remain outstanding.

The claim references use the committed model. The draft of `resp-270` proposes a different explicit build trigger and `resp-233` changes retirement timing. Reconcile these before implementation while retaining the [resource-ceiling amendment](../CBG-COPY-01/resource-ceilings-amendment.md).

This decision covers the specification and backlog entry only. The maintainer retains approval and closure authority. Implementation, independent verification, platform qualification and release remain separate decisions.
