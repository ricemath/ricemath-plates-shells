#!/usr/bin/env bash
# Use a runner-provided JDK; this script installs and downloads nothing.
set -euo pipefail
for version in 25 24 23 22; do
  for architecture in ARM64 X64; do
    name="JAVA_HOME_${version}_${architecture}"
    candidate="${!name:-}"
    if [[ -n "$candidate" ]]; then
      if command -v cygpath >/dev/null 2>&1; then candidate=$(cygpath -u "$candidate"); fi
      if [[ -x "$candidate/bin/javac" ]]; then
        export JAVA_HOME="$candidate"
        export PATH="$JAVA_HOME/bin:$PATH"
        exec "$@"
      fi
    fi
  done
done
if javac --release 22 -version >/dev/null 2>&1; then exec "$@"; fi
echo 'ERROR: a runner-provided JDK 22 or later is required' >&2
exit 1
