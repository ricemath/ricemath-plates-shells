# Worker notes: PLATES-ALPINE-JOB-USES-ONLY-SH

- Plan: the working tree already holds the bash-array fix (`set --` in the Alpine job of release-ci.yml and its docs/sources copy) and tests/alpine_job_sh.rs.
- Step 1: run tests/alpine_job_sh.rs and the gate; fix only what fails.
- Step 2: check CHANGELOG.md entry, cargo fmt --check, clippy on the new test file.
- Known caveat: the Alpine docker command quotes its script with single quotes, and the inner `path='...'` uses single quotes too. This is the base text; not changed here.
