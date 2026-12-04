Plan: port float helpers, replay helper, Plate/Edge, CircularUniform to go/ (6 new files, <=400 lines).
Read Rust sources first; write tests with the code; run go test, then tools/gate.sh.
- 2026-12-04T04:07:09Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: docs/worker-notes/demand-a1bfefdeaaef44c98f624a852e40d475.md, go/circular.go, go/circular_test.go, go/float.go, go/plate.go, go/plate_test.go, go/replay_test.go.
Done: code and tests written; mutation (1+2^-40) gave 36 failed rows; final gate run next.
