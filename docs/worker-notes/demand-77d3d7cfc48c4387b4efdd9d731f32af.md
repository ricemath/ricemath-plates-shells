# Worker notes: PLATES-ALPINE-JOB-USES-ONLY-SH

- Plan: the working tree already holds the bash-array fix (`set --` in the Alpine job of release-ci.yml and its docs/sources copy) and tests/alpine_job_sh.rs.
- Step 1: run tests/alpine_job_sh.rs and the gate; fix only what fails.
- Step 2: check CHANGELOG.md entry, cargo fmt --check, clippy on the new test file.
- Known caveat: the Alpine docker command quotes its script with single quotes, and the inner `path='...'` uses single quotes too. This is the base text; not changed here.
- 2026-12-26T18:15:55Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:16:56Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:17:56Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:18:57Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:19:57Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:20:58Z launcher: no commit for 60 s; 394 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:21:59Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:23:00Z launcher: no commit for 60 s; 515 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:24:00Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:25:01Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:26:02Z launcher: no commit for 60 s; 697 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:27:03Z launcher: no commit for 60 s; 758 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:28:04Z launcher: no commit for 60 s; 819 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
- 2026-12-26T18:29:04Z launcher: no commit for 60 s; 880 s elapsed. Files changed so far: docs/worker-notes/demand-77d3d7cfc48c4387b4efdd9d731f32af.md.
