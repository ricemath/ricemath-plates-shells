Plan: read Cargo.toml include, gate.sh, release-ci.yml; edit include, add gate step, workflow, check.
Edited Cargo.toml include excludes. Next: gate step, workflow, test, changelog.
Added gate step; running it standalone.
Gate step works (182 tests, fallback when core 0.1.3 unpublished). Next: workflow, mjs test, docs, changelog, aarch64 check.
Workflow edited + cross.toml; fixing template copy; then mjs test, changelog, gate.
