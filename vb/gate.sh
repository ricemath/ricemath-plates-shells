#!/usr/bin/env bash
# Visual Basic gate: build the tests and the example, run them, compare the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
command -v python3 >/dev/null 2>&1 || { echo "ERROR: Visual Basic: python3 is not installed" >&2; exit 1; }

echo "Visual Basic: native library"
nice -n 10 cargo build --release --offline --locked -p ricemath-plates-shells-capi
lib="$PWD/target/release/libricemath_plates_shells_capi.so"
[ -f "$lib" ] || { echo "ERROR: Visual Basic: $lib was not made" >&2; exit 1; }

# The replay data are the files that the C# step reads: tests/fixtures and tests/data.
# They are in the repository; no earlier step writes them.
out=target/vb
rm -rf "$out/nosrc"
mkdir -p "$out/nosrc" "$out/page"

echo "Visual Basic: restore with an empty package source, build with warnings as errors"
for project in vb/tests/RiceMath.PlatesShells.Vb.Tests.vbproj vb/example/Example.vbproj; do
  dotnet restore "$project" -nologo -p:RestoreSources="$PWD/$out/nosrc"
  dotnet build "$project" -c Release --no-restore -nologo -warnaserror
done

echo "Visual Basic: the example of the page is the example project"
awk '/^```vb$/ {if (!done) {on = 1; next}} /^```$/ {if (on) {on = 0; done = 1}} on' vb/README.md > "$out/page/Program.vb"
awk '/^Output:$/ {seen = 1; next} seen && /^```text$/ {on = 1; next} on && /^```$/ {exit} on' vb/README.md > "$out/page/expected.txt"
[ -s "$out/page/Program.vb" ] && [ -s "$out/page/expected.txt" ] || { echo "ERROR: Visual Basic: the page has no example or no output" >&2; exit 1; }
tail -n +2 vb/example/Program.vb | diff -u - "$out/page/Program.vb"

echo "Visual Basic: tests"
RICEMATH_PLATES_SHELLS_LIB="$lib" dotnet run --project vb/tests/RiceMath.PlatesShells.Vb.Tests.vbproj -c Release --no-build --no-restore

echo "Visual Basic: example"
RICEMATH_PLATES_SHELLS_LIB="$lib" dotnet run --project vb/example/Example.vbproj -c Release --no-build --no-restore > "$out/page/actual.txt"
diff -u "$out/page/expected.txt" "$out/page/actual.txt"
echo "Visual Basic: all tests passed"
