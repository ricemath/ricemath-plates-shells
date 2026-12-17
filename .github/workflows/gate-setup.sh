#!/usr/bin/env bash
# Install gate prerequisites on the CI runner; the gate itself stays offline.
set -euo pipefail
cd "$(dirname "$0")/../.."
sudo apt-get update
<<<<<<< HEAD
sudo apt-get install -y --no-install-recommends binutils build-essential clang-tidy cppcheck gnucobol octave liboctave-dev libffi-platypus-perl libperl-critic-perl libtest2-suite-perl perltidy python3-venv qemu-user gcc-aarch64-linux-gnu wine gcc-mingw-w64-x86-64 gfortran
=======
sudo apt-get install -y --no-install-recommends binutils build-essential clang-tidy cppcheck octave liboctave-dev libffi-platypus-perl libperl-critic-perl libtest2-suite-perl r-base r-cran-testthat perltidy python3-venv qemu-user gcc-aarch64-linux-gnu wine gcc-mingw-w64-x86-64 gfortran
>>>>>>> origin/dev-001
rustup target add thumbv7em-none-eabihf wasm32-unknown-unknown aarch64-unknown-linux-gnu x86_64-pc-windows-gnu
sudo npm install --global typescript@5.9.3
sudo npm install --prefix "${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}" typescript@5.9.3 eslint@9.39.5 typescript-eslint@8.74.0 prettier@3.10.1 @types/node@22.20.7
python3 -m pip install --user --break-system-packages ruff==0.17.6 pytest==9.2.0 maturin==1.16.0 setuptools==78.1.1 wheel==0.46.3 miss-hit==0.9.44 fpm==0.14.0
go install mvdan.cc/gofumpt@v0.8.0
go install golang.org/x/tools/cmd/goimports@v0.31.0
go install honnef.co/go/tools/cmd/staticcheck@v0.8.2
go install github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0
# A package outside the workspace has its own lockfile and dependency cache.
while IFS= read -r -d '' lockfile; do
  cargo fetch --locked --manifest-path "${lockfile%Cargo.lock}Cargo.toml"
done < <(git ls-files -z -- Cargo.lock '**/Cargo.lock')
