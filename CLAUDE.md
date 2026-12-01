# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source denylist, the fixture rule, the one-file-set-per-row
rule, the lint standard and the citation rule. They apply to every task here and override convenience.

Short form: never type a fixture value; never read Numerical Recipes, GSL or other GPL/LGPL code; do not
write plate, shell or finite element code of another program from memory; no design code content; a function row edits only its own module,
test and spec files; put a new file in a folder, never in the repository root; no `allow` and no new
`expect` of a lint; never write a citation locator you did not read; do not publish or push; keep
`tools/gate.sh` green (`GATE GREEN`).
