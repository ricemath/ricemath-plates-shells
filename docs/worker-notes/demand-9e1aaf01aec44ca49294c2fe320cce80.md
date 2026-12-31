I will inspect number form generation, tests, docs, and gate rules.
I will complete existing lists, add focused checks, and write user guidance.
I will avoid whole-gate execution because this run is time limited.
I will run targeted generator, Rust, formatting, and lint checks.
Generator found missing batch and convergence inventories and stale joined TSV.
Added inventories; convergence uses higher-order callbacks, so generator leaves examples open.
Next I will add the requested isolated generator regression and complete gate step.
First targeted Rust test found missing temp-dir environment and uncovered generic-forwarding bug.
Fixed callback generic generation; changed test scratch path to unique system temp directory.
Next run targeted test, docs examples, and relevant lint checks.
Packaged crate test passed; test correctly skips repository-tool checks without tools directory.
Focused docs and lint scripts passed; rustfmt found formatting only, now formatted.
Clippy and focused Rust suite are running; next inspect final diff and rerun any failure.
