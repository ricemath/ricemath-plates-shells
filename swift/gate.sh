#!/usr/bin/env bash
# Swift package gate: generator check, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
command -v python3 >/dev/null 2>&1 || { echo "ERROR: Swift: python3 is not installed" >&2; exit 1; }

echo "Swift: the generated files agree with the C headers"
python3 -I tools/gen_swift.py --check

echo "Swift: native library"
nice -n 10 cargo build --release --offline --locked -p ricemath-plates-shells-capi
lib_dir="$PWD/target/release"
[ -f "$lib_dir/libricemath_plates_shells_capi.so" ] || { echo "ERROR: Swift: the C library was not made" >&2; exit 1; }

out="$PWD/target/swift"
mkdir -p "$out"
# The replay data are the files that the Java steps read: tests/fixtures and tests/data.
# They are in the repository; no earlier step writes them.
flags=(-Xswiftc -warnings-as-errors -Xlinker "-L$lib_dir" -Xlinker -rpath -Xlinker "$lib_dir")

echo "Swift: build (all warnings are errors)"
swift build --package-path swift --scratch-path "$out" "${flags[@]}"

echo "Swift: tests"
swift test --package-path swift --scratch-path "$out" "${flags[@]}" 2>&1 | tee "$out/test.log"
line="$(grep -E 'Executed [0-9]+ tests?, with' "$out/test.log" | tail -n 1 || true)"
count="$(sed -n 's/.*Executed \([0-9][0-9]*\) test.*/\1/p' <<< "$line")"
skipped="$(sed -n 's/.* \([0-9][0-9]*\) tests\{0,1\} skipped.*/\1/p' <<< "$line")"
failed="$(sed -n 's/.* \([0-9][0-9]*\) failures\{0,1\}.*/\1/p' <<< "$line")"
count="${count:-0}"
skipped="${skipped:-0}"
failed="${failed:-1}"
if [ "$count" -lt 1 ] || [ "$skipped" -ne 0 ] || [ "$failed" -ne 0 ]; then
  echo "ERROR: Swift: $count tests, $skipped skipped, $failed failures" >&2
  exit 1
fi

echo "Swift: the example of the page"
mkdir -p "$out/example"
awk '/^```swift$/ {n++; if (n == 2) {on = 1; next}} /^```$/ {if (on) {on = 0}} on' swift/README.md > "$out/example/main.swift"
awk '/^Output:$/ {seen = 1; next} seen && /^```text$/ {on = 1; next} on && /^```$/ {exit} on' swift/README.md > "$out/example/expected.txt"
[ -s "$out/example/main.swift" ] && [ -s "$out/example/expected.txt" ] || { echo "ERROR: Swift: the page has no example or no output" >&2; exit 1; }
diff -u "$out/example/main.swift" swift/Sources/RiceMathPlatesShellsExample/main.swift
"$out/debug/RiceMathPlatesShellsExample" > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt"
echo "Swift: all tests passed ($count tests)"
