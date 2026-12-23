# COD-148 · Retirement order approval

The maintainer delegated engineering decisions for [COD-148](https://linear.app/codebasegraph/issue/COD-148).
The engineering decisions agent approved [retirement-order.md revision 0.2](https://github.com/rabii-chaarani/codebaseGraph/blob/cd2bf088b178dce64e951cafa218894651a38dac/docs/specs/CBG-DISK-01/retirement-order.md)
at cd2bf088b178dce64e951cafa218894651a38dac for the new managed
run-root selection guard and its regressions in #801. Apply this only
to new removal selection. Preserve durable replay, terminal outputs,
phase progress, existing protections and verification requirements.
No authority to adopt orphaned records, merge, release or close.
