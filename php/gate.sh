#!/usr/bin/env bash
# Gate of the PHP package: generated files, syntax, and the test programs.
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || dirname "$(dirname "$(readlink -f "$0")")")"

command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
if ! php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);'; then
  echo "PHP: version $(php -r 'echo PHP_VERSION;') is older than 8.2" >&2
  exit 1
fi
if ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
  echo "PHP: the ffi extension is not loaded" >&2
  exit 1
fi

echo "== PHP: generated files are current"
python3 -I tools/gen_php.py --check

echo "== PHP: build the C library"
cargo build --release --offline --locked -p ricemath-plates-shells-capi
lib="$PWD/target/release/libricemath_plates_shells_capi.so"
[ -f "$lib" ] || { echo "PHP: $lib was not built" >&2; exit 1; }
mkdir -p target/php

# The replay data is in tests/fixtures and tests/data: the Java step reads them in place and no
# command of that step writes them, so this step does the same.
echo "== PHP: syntax"
for f in $(find php -name '*.php' | sort); do php -l "$f" >/dev/null; done

echo "== PHP: tests and the examples of the page"
export RICEMATH_PLATES_SHELLS_LIB="$lib"
for t in coverage errors replay loader page; do
  echo "-- $t"
  php -d ffi.enable=1 -d error_reporting=E_ALL "php/tests/$t.php"
done
echo "PHP GREEN"
