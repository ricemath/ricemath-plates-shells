I will inspect the repository plan and the float conversion lint exception.
I will preserve the public API and conversion results while removing the listed exception.
I will shrink the lint baseline and run focused checks followed by tools/gate.sh.
Confirmed the sole baseline entry is the intentional narrowing cast; removed its exception first to reproduce the Clippy failure, then will implement explicit nearest-even bit conversion.
