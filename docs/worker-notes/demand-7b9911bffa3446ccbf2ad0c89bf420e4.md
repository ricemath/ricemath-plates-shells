Plan: make python/pyo3 Cargo.toml depend on ricemath-core by path vendor/generated/num-core so maturin packs it.
Gate: remove copy steps, unpack sdist in empty dir, check vendor/generated/num-core/Cargo.toml, build from there.
Prove gate step fails on base first.
Base sdist lacks vendor/ (proved). Changed pyo3 Cargo.toml (dep + kept patch inside package), lock refreshed offline, removed gate copy step. New sdist holds num-core. Next: run gate.
- 2026-12-26T13:36:05Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:37:06Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:38:07Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:39:07Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:40:08Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:41:08Z launcher: no commit for 60 s; 423 s elapsed. Files changed so far: docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:42:09Z launcher: no commit for 60 s; 484 s elapsed. Files changed so far: docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:43:09Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:44:10Z launcher: no commit for 60 s; 605 s elapsed. Files changed so far: docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:46:10Z launcher: no commit for 60 s; 725 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:47:11Z launcher: no commit for 60 s; 786 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:48:12Z launcher: no commit for 60 s; 847 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:49:12Z launcher: no commit for 60 s; 907 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:50:13Z launcher: no commit for 60 s; 968 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:51:14Z launcher: no commit for 60 s; 1029 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:52:14Z launcher: no commit for 60 s; 1089 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:53:15Z launcher: no commit for 60 s; 1150 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
Gate sdist check: SNAPSHOT not in num-core include; dropped from need list (DoD needs Cargo.toml only). Rerunning gate.
- 2026-12-26T13:54:46Z launcher: no commit for 60 s; 1241 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- 2026-12-26T13:55:46Z launcher: no commit for 60 s; 1301 s elapsed. Files changed so far: CHANGELOG.md, docs/worker-notes/demand-7b9911bffa3446ccbf2ad0c89bf420e4.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
