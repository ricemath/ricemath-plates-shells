#!/usr/bin/env bash
# Kotlin package gate: generator check, compile, tests and the example of the page.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java python3; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: Kotlin: $tool is not installed" >&2; exit 1; }
done
kotlin_home="$(dirname "$(readlink -f "$(command -v kotlinc)")")"
stdlib="$kotlin_home/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "ERROR: Kotlin: kotlin-stdlib.jar is not in $kotlin_home/../lib" >&2; exit 1; }
stdlib="$(readlink -f "$stdlib")"

echo "Kotlin: the generated files agree with the Java sources"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: native library"
nice -n 10 cargo build --release --offline --locked -p ricemath-plates-shells-capi
lib="$PWD/target/release/libricemath_plates_shells_capi.so"
[ -f "$lib" ] || { echo "ERROR: Kotlin: $lib was not made" >&2; exit 1; }

out=target/kotlin
# The replay data are the files that the Java steps read: tests/fixtures and tests/data.
# They are in the repository; no earlier step writes them.
mkdir -p "$out/java" "$out/classes" "$out/tests" "$out/example"
echo "Kotlin: compile the Java sources and the Kotlin package (all warnings are errors)"
javac --release 22 -Xlint:all -Werror -d "$out/java" java/src/main/java/com/ricemath/platesshells/*.java
kotlinc -Werror -jvm-target 22 -cp "$out/java" -d "$out/classes" kotlin/src/main/kotlin/com/ricemath/platesshells/kotlin/*.kt
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/tests" kotlin/src/test/kotlin/*.kt

run() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.plates-shells.lib="$lib" "$@"
}
for name in coverage replay errors page; do
  echo "Kotlin: test $name"
  run -cp "$out/java:$out/classes:$out/tests:$stdlib" TestMainKt "$name"
done

echo "Kotlin: the example of the page"
awk '/^```kotlin$/ {if (!done) {on = 1; next}} /^```$/ {if (on) {on = 0; done = 1}} on' kotlin/README.md > "$out/example/Example.kt"
awk '/^Output:$/ {seen = 1; next} seen && /^```text$/ {on = 1; next} on && /^```$/ {exit} on' kotlin/README.md > "$out/example/expected.txt"
[ -s "$out/example/Example.kt" ] && [ -s "$out/example/expected.txt" ] || { echo "ERROR: Kotlin: the page has no example or no output" >&2; exit 1; }
kotlinc -Werror -jvm-target 22 -cp "$out/java:$out/classes" -d "$out/example/classes" "$out/example/Example.kt"
run -cp "$out/java:$out/classes:$out/example/classes:$stdlib" ExampleKt > "$out/example/actual.txt"
diff -u "$out/example/expected.txt" "$out/example/actual.txt"
echo "Kotlin: all tests passed"
