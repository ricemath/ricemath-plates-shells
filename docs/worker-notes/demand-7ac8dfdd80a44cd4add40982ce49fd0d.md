Plan: make missing gprbuild a failure in tools/gate.sh Ada build/test steps; update .github/workflows/gate-prerequisites.mjs skip expectations; add a test running that part with PATH lacking gprbuild; update docs/ada.md and changelog.
Edited gate.sh (gprbuild/AUnit skip -> fail), mjs list + new Ada tests. Next: run node --test on mjs, docs+changelog.
mjs tests pass (105). Now running Ada build+AUnit steps with real gprbuild via /tmp/ada-run.log.
