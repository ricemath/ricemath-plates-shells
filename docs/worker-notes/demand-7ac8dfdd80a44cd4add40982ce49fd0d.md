Plan: make missing gprbuild a failure in tools/gate.sh Ada build/test steps; update .github/workflows/gate-prerequisites.mjs skip expectations; add a test running that part with PATH lacking gprbuild; update docs/ada.md and changelog.
Edited gate.sh (gprbuild/AUnit skip -> fail), mjs list + new Ada tests. Next: run node --test on mjs, docs+changelog.
mjs tests pass (105). Now running Ada build+AUnit steps with real gprbuild via /tmp/ada-run.log.
- 2026-12-29T16:54:43Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, CHANGELOG.md, docs/ada.md, docs/worker-notes/demand-7ac8dfdd80a44cd4add40982ce49fd0d.md, tools/gate.sh.
Ada build + AUnit ran here: AUnit 15 successful, 0 failed. Finishing: commit and final message.
