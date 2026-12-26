#!/usr/bin/env bash
# Install the Python source package in a new environment with no built C library, then replay.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <fixture results file>
set -euo pipefail

fail() { echo "sdist_install_check: $*" >&2; exit 1; }
[[ $# -eq 2 ]] || fail "usage: $0 <folder with the .tar.gz> <results file>"
repo=$(cd "$(dirname "$0")/../.." && pwd)
folder=$(cd "$1" && pwd)
results=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
[[ -f $results ]] || fail "no results file $results"
mapfile -t archives < <(find "$folder" -maxdepth 1 -name 'pyrmathplatesshells-*.tar.gz' | sort)
[[ ${#archives[@]} -eq 1 ]] || fail "expected one source package in $folder, found ${#archives[@]}"

work=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
python3 -m venv --system-site-packages "$work/venv"
py="$work/venv/bin/python"
[[ -x $py ]] || py="$work/venv/Scripts/python.exe"
unset RICEMATH_PLATES_SHELLS_LIB PYTHONPATH RICEMATH_PLATES_SHELLS_PYO3

offline=()
[[ ${CARGO_NET_OFFLINE:-} == false ]] || offline=(--offline)

# Unpack the package in its own empty folder: the shared number crate must be in the package itself.
mkdir "$work/unpacked"
tar -xzf "${archives[0]}" -C "$work/unpacked"
mapfile -t roots < <(find "$work/unpacked" -mindepth 1 -maxdepth 1 -type d)
[[ ${#roots[@]} -eq 1 ]] || fail "the source package has no single top folder"
[[ -f ${roots[0]}/vendor/generated/num-core/Cargo.toml ]] || fail "the source package lacks vendor/generated/num-core/Cargo.toml"

if "$py" -c 'import maturin' 2>/dev/null; then
  "$py" -m pip install --no-deps --no-build-isolation -q "${archives[0]}"
else
  # maturin is only a program here: build the wheel from the unpacked folder, install it.
  (cd "${roots[0]}" && maturin build --quiet --release "${offline[@]}" --out "$work/wheels")
  "$py" -m pip install --no-deps --no-index -q "$work"/wheels/pyrmathplatesshells-*.whl
fi

site=$("$py" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
[[ ! -e $site/pyrmathplatesshells/_lib ]] || fail "_lib/ exists in the install"
mkdir "$work/run"
cd "$work/run"
loaded=$("$py" -c '
from pyrmathplatesshells import _native
print(_native.module_file())
print(_native.LIB._name)
')
module=$(sed -n 1p <<<"$loaded")
library=$(sed -n 2p <<<"$loaded")
[[ -n $module && $module != None ]] || fail "no pyo3 module file found"
[[ $library == "$module" ]] || fail "the ctypes layer loaded $library, not the module file $module"

RICEMATH_PLATES_SHELLS_RESULTS="$results" RICEMATH_PLATES_SHELLS_REQUIRE_PYO3=1 \
  PYTHONDONTWRITEBYTECODE=1 \
  "$py" -m pytest -q -p no:cacheprovider --import-mode=importlib "$repo/python/tests/test_replay.py"
echo "sdist_install_check: ok"
