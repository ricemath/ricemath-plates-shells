Plan: make python/pyo3 Cargo.toml depend on ricemath-core by path vendor/generated/num-core so maturin packs it.
Gate: remove copy steps, unpack sdist in empty dir, check vendor/generated/num-core/Cargo.toml, build from there.
Prove gate step fails on base first.
Base sdist lacks vendor/ (proved). Changed pyo3 Cargo.toml (dep + kept patch inside package), lock refreshed offline, removed gate copy step. New sdist holds num-core. Next: run gate.
