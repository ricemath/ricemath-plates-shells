KEY_TAIL: SVERIF-FIX-R2-1-ORACLE-README-PATH
TITLE: Platesshells SVERIF fix R2-1: remove the absolute machine path from tools/oracle/README.md
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 (D6.11). No ignored test is turned on. Files it may change: tools/oracle/README.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tools/oracle/README.md, when `grep -rn '/home/' tools docs src tests capi wasm go python README.md PLAN.md` runs, then no line names a machine path.
2. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-2-D1-D6-D7-CHECKS
TITLE: Platesshells SVERIF fix R2-2: check the D1, D6 and D7 statements that report.md marks SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 (D1.2, D1.4 to D1.8, D1.10 to D1.14, D6.1 to D6.10, D6.12, D7.2 to D7.4, D7.6 to D7.9, D7.11, D7.12). No ignored test is turned on. Files it may change: docs/sverif/report.md, docs/sverif/followups.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each listed statement, when its Check column command or read is done, then report.md marks it yes with the command and its output, or no with the finding.
2. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

KEY_TAIL: SVERIF-FIX-R2-3-BINDING-CHECKS
TITLE: Platesshells SVERIF fix R2-3: check the D5 binding statements that report.md marks SKIPPED
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 and F2 (D5.2 to D5.11, D5.13 to D5.20). No ignored test is turned on. Files it may change: docs/sverif/report.md, docs/sverif/followups.md. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the built C library, when python/tests/test_status.py runs, then it passes and D5.16 is marked yes.
2. Given the Node and Go checks of the D5 Check column, when each runs, then report.md marks D5.2 to D5.20 yes or no with the command output.
3. Given the head, when `tools/gate.sh` runs, then it exits 0 and its last line is GATE GREEN.

<<<<<<< HEAD
## R2-3 verification record (2026-12-06)

The D5 checks above were performed; docs/sverif/report.md records every D5.2 to D5.20
as yes or no with command output and read evidence. F2 is closed: the built C library
loads and the Python status tests pass (13 cases, kinds 1 to 4). No ignored test was enabled.
The original task definitions and criteria above are unchanged.

F4 remains open as a validation coverage finding: D5.5, D5.9, D5.13 and D5.17 need
fresh-point comparisons through the bindings, distinct from the passing committed-fixture
replays. D5.8 needs proof of the Wasm wrapper's handling of module-returned kinds 2/3/4
(the constructor checks alone do not prove this). D5.19 needs the same negative-radius
probe through Go to complete the four-binding matrix. No wrong value was observed.
These are findings from the checks, not changes to the planned task.
=======
## R2-2 verification outcome (2026-12-06)

The R2-2 checks are recorded in report.md; this outcome does not rewrite the work packets above.
All 31 targeted statements have a yes/no decision with evidence. No ignored test was enabled.
The remaining D5 checks belong to R2-3, and D6.11 remains assigned to R2-1.

| Finding | Statements | Remaining work identified by verification |
|---|---|---|
| F4 | D1.8 | Upstream completeness cannot be established without an available, permitted source inventory; do not infer it from the 19-function release scope. |
| F5 | D7.9 | Provide sign/constant mutation evidence for each scope function; distinguish equivalent mutations and timeouts from killed mutations. Existing reports cover only Float, Levy and the C boundary. |
| F6 | D6.1, D6.3 | Add per-function source/locator/read citations and the explicit computation rule for f32. Preserve read: none and missing book locators unless source text is actually read. |
| F7 | D6.9 | Reconcile the stale binding entries in PLAN.md Later with the implemented bindings and README, through an owner-authorized plan update. |
| F8 | D7.4 | Distinguish fixture rounding bounds from convergence and property bounds in verification criteria; fixture replay already enforces the committed row bounds. |

These are documentation or evidence findings; no incorrect numerical result was found.
>>>>>>> 421eaf051793f8aeada4d73b390061240cdf4ffd
