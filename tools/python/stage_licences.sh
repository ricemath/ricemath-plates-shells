#!/usr/bin/env bash
# Copies the licence files of the repository root into python/, so that maturin puts them in
# every wheel (license-files in python/pyproject.toml). Stops when one of them is missing.
# Run it from anywhere; it works in the repository root: bash tools/python/stage_licences.sh
set -euo pipefail
root="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$root"
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  if [ ! -f "$name" ]; then
    echo "stage_licences: ERROR: $name is missing in the repository root" >&2
    exit 1
  fi
  cp "$name" "python/$name"
done
echo "stage_licences: copied LICENSE-MIT, LICENSE-APACHE and NOTICE into python/"
