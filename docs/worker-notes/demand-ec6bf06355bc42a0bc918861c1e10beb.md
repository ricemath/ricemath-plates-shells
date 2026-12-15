Continue the existing Ada circular-load and cylinder-edge implementation.
Read the plan and local rules, then inspect the retained formatting findings.
Apply the smallest fixes that preserve the public API and fixture tests.
Run focused Ada checks and tools/gate.sh; report the observed result.
Reproduced all four gnatformat failures; applied the project formatter to those four source files only.
Project formatting check and focused Ada build pass; AUnit runner and full gate are running. Diff review confirms formatting-only source edits.
