# COD-165 CI amendment approval

Engineering_decisions approved CI-A1–CI-A3 of [ci-amendment.md](ci-amendment.md) at exact remotely available Git SHA `23e71d5b99a0af929f4ef116e580e202ebeb5204`. The [decision entry](https://linear.app/codebasegraph/issue/COD-165/align-dev-and-the-syntax-only-work-with-the-520-main-baseline#comment-e311a9e0) records the delegated approval.

On draft PR #809's candidate branch, edit only `.github/workflows/ci.yml`, adding `- dev` under `on.pull_request.branches`. The source change must be a one-line diff against exact `main` `39ecad3eea8b028c2578aea58c63df0eb49b6b33`; all product files, push/release filters, jobs, permissions, and checks remain unchanged. Keep this approval and its evidence on the separate COD-165 docs ref.

Required checks: YAML/static diff; full hosted Actions `required` on the final candidate SHA and `dev` PR base, including mandatory Linux, macOS and Windows work; focused independent review. A failed or absent check leaves #809 draft. This approval does not cover `dev` or `main` changes, ruleset changes, merge or release. The maintainer's one-time linear-history policy decision remains pending.
