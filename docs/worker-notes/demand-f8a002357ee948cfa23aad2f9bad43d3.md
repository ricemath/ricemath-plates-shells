Plan: read Cargo.toml include, gate.sh, release-ci.yml; edit include, add gate step, workflow, check.
Edited Cargo.toml include excludes. Next: gate step, workflow, test, changelog.
Added gate step; running it standalone.
Gate step works (182 tests, fallback when core 0.1.3 unpublished). Next: workflow, mjs test, docs, changelog, aarch64 check.
Workflow edited + cross.toml; fixing template copy; then mjs test, changelog, gate.
- 2026-12-26T15:20:34Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: .github/cross.toml, .github/workflows/gate-prerequisites.mjs, .github/workflows/release-ci.yml, CHANGELOG.md, Cargo.toml, docs/ci-template.md, docs/sources/ci-template/release-ci.yml, docs/worker-notes/demand-f8a002357ee948cfa23aad2f9bad43d3.md, tools/gate.sh.
Committed all; gate running in background (target/gate.log).
- 2026-12-26T15:22:35Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: .github/cross.toml, .github/workflows/gate-prerequisites.mjs, .github/workflows/release-ci.yml, CHANGELOG.md, Cargo.toml, docs/ci-template.md, docs/sources/ci-template/release-ci.yml, docs/worker-notes/demand-f8a002357ee948cfa23aad2f9bad43d3.md, tools/gate.sh.
- 2026-12-26T15:23:35Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: .github/cross.toml, .github/workflows/gate-prerequisites.mjs, .github/workflows/release-ci.yml, CHANGELOG.md, Cargo.toml, docs/ci-template.md, docs/sources/ci-template/release-ci.yml, docs/worker-notes/demand-f8a002357ee948cfa23aad2f9bad43d3.md, tools/gate.sh.
- 2026-12-26T15:24:37Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: .github/cross.toml, .github/workflows/gate-prerequisites.mjs, .github/workflows/release-ci.yml, CHANGELOG.md, Cargo.toml, docs/ci-template.md, docs/sources/ci-template/release-ci.yml, docs/worker-notes/demand-f8a002357ee948cfa23aad2f9bad43d3.md, tools/gate.sh.
