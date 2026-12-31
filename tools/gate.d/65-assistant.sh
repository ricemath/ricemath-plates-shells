# Assistant examples and search use the same compiled C library as the Python tests.
step "Assistant catalog: missing-entry self-test, examples, search, and installed resource"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_PLATES_SHELLS_LIB="$PWD/target/release/libricemath_plates_shells_capi.so" \
  python3 tools/check_assistant.py pyrmathplatesshells --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 \
  RICEMATH_PLATES_SHELLS_LIB="$PWD/target/release/libricemath_plates_shells_capi.so" \
  python3 tools/check_assistant.py pyrmathplatesshells
(
  cd target/wheel-run
  env -u RICEMATH_PLATES_SHELLS_LIB -u RICEMATH_PLATES_SHELLS_PYO3 -u PYTHONPATH \
    PYTHONDONTWRITEBYTECODE=1 \
    "$repo/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib \
    "$repo/python/tests/test_assistant.py"
)
