#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
# Check all prerequisites together before a build or scoped gate can start.
require_tools() {
  local missing=0 tool installed target module
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      printf 'MISSING TOOL: %s\n' "$tool" >&2
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1; then
    if installed=$(rustup target list --installed); then
      for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu aarch64-unknown-linux-gnu; do
        case $'\n'"$installed"$'\n' in
          *$'\n'"$target"$'\n'*) ;;
          *) printf 'MISSING TOOL: Rust target %s\n' "$target" >&2; missing=1 ;;
        esac
      done
    else
      printf 'MISSING TOOL: Rust targets (rustup target list --installed failed)\n' >&2
      missing=1
    fi
  fi
  if command -v cargo >/dev/null 2>&1; then
    for tool in fmt clippy; do
      if ! cargo "$tool" --version >/dev/null 2>&1; then
        [ "$tool" != fmt ] || tool=rustfmt
        printf 'MISSING TOOL: Rust component %s\n' "$tool" >&2
        missing=1
      fi
    done
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in FFI::Platypus Test2::V0; do
      if ! perl "-M$module" -e1 2>/dev/null; then
        printf 'MISSING TOOL: Perl module %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest setuptools wheel pip venv; do
      if ! python3 -c "import $module" 2>/dev/null; then
        printf 'MISSING TOOL: Python module %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for module in testthat codetools; do
      if ! Rscript -e "library($module)" >/dev/null 2>&1; then
        printf 'MISSING TOOL: R package %s\n' "$module" >&2
        missing=1
      fi
    done
  fi
  if command -v php >/dev/null 2>&1 && ! php -r 'exit(extension_loaded("ffi") ? 0 : 1);'; then
    printf 'MISSING TOOL: PHP extension ffi\n' >&2
    missing=1
  fi
  for module in @types/node typescript-eslint; do
    if [ ! -d "$JS_TOOLS/node_modules/$module" ]; then
      printf 'MISSING TOOL: %s\n' "$module" >&2
      missing=1
    fi
  done
  [ "$missing" -eq 0 ]
}
# Later steps and sourced parts use the same diagnostic for standalone checks.
require_tool() {
  command -v "$1" >/dev/null 2>&1 || { printf 'MISSING TOOL: %s\n' "$1" >&2; exit 1; }
}
qemu_aarch64=qemu-aarch64
if ! command -v "$qemu_aarch64" >/dev/null 2>&1 && command -v qemu-aarch64-static >/dev/null 2>&1; then
  qemu_aarch64=qemu-aarch64-static
fi
require_tools bash dirname basename cmp head tail chmod rustc ld as ar env cat mkdir cp find sort grep sed awk tr cut diff tar mktemp git make nice uname readlink tee touch \
  c++ cargo cc dotnet cobc clang-tidy cppcheck fpm g++ gcc gfortran go gofmt gofumpt goimports golangci-lint \
  nm node octave mkoctfile mh_lint mh_style perl perlcritic perltidy podchecker prove python3 R Rscript ruff rustup \
  staticcheck tsc eslint prettier pyright maturin gprbuild gnatformat gnatcheck gnatprove javac java javadoc jar \
  kotlinc php swift pkg-config wine x86_64-w64-mingw32-gcc aarch64-linux-gnu-gcc "$qemu_aarch64" || exit 1

cd "$(dirname "$0")/.."
# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "NOTICE carries the licence texts of the compiled crates (third_party_notices --check)"
python3 -I tools/third_party_notices.py --check

step "workflow actions are pinned by full commit hash"
node --input-type=module <<'JS'
import { existsSync, readdirSync, readFileSync } from 'node:fs';
const folder = '.github/workflows';
const pinned = /^\s*(?:-\s*)?uses:\s+[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+(?:\/[A-Za-z0-9_.-]+)*@[a-fA-F0-9]{40} +# +\S.*$/;
for (const file of existsSync(folder) ? readdirSync(folder).filter(f => f.endsWith('.yml')) : []) {
  const lines = readFileSync(`${folder}/${file}`, 'utf8').split(/\r?\n/);
  for (const [index, line] of lines.entries()) {
    if (/^\s*(?:-\s*)?uses\s*:/.test(line) && !pinned.test(line)) {
      console.error(`gate: ERROR: workflow action is not pinned by full commit hash (${folder}/${file}:${index + 1})`);
      process.exitCode = 1;
    }
  }
}
JS

step "no workflow names a retired macOS runner (macos-13, macos-14)"
node tools/check_macos_runners.mjs .

step "npm package and C archive carry LICENSE-MIT, LICENSE-APACHE and NOTICE"
python3 -I - <<'PY'
import json
import pathlib
import sys

root = pathlib.Path(".")
problems = []
if "cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/" not in (root / "wasm/build-npm.sh").read_text(encoding="utf-8"):
    problems.append("wasm/build-npm.sh does not copy NOTICE")
files = json.loads((root / "wasm/js/package.json").read_text(encoding="utf-8")).get("files", [])
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    if name not in files:
        problems.append(f"wasm/js/package.json files lacks {name}")
if 'cp LICENSE-MIT LICENSE-APACHE NOTICE "$package/"' not in (root / ".github/workflows/c-release.yml").read_text(encoding="utf-8"):
    problems.append("c-release.yml does not copy NOTICE into the C archive")
if problems:
    sys.exit("licence files: " + "; ".join(problems))
PY

step "action pins: no known-bad pypa pin, every ref a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py

step "npm workflow: publish only on tag npm-v*, environment npm, dry run on manual run (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels.yml publishes py-v* tags only, with trusted publishing"
node --input-type=module <<'JS'
import { existsSync, readFileSync } from 'node:fs';
const file = '.github/workflows/wheels.yml';
// No file: nothing to check (the pinned-action step above covers the other workflows).
if (!existsSync(file)) process.exit(0);
const text = readFileSync(file, 'utf8');
const problems = [];
const need = (ok, message) => { if (!ok) problems.push(message); };
const onBlock = text.match(/^on:\n([\s\S]*?)^permissions:/m);
need(onBlock !== null, 'no on: block');
if (onBlock) {
  const tags = onBlock[1].match(/tags:\s*\[(.*?)\]/);
  need(tags !== null && tags[1].trim() === '"py-v*"', 'push tags must be exactly py-v*');
  need(/^\s*workflow_dispatch:/m.test(onBlock[1]), 'workflow_dispatch is missing');
  need(!/"v\*"/.test(onBlock[1]), 'a v* tag trigger remains');
}
const jobs = text.split(/^  (?=[a-z_-]+:\n)/m).slice(1);
const job = (name) => jobs.find((j) => j.startsWith(`${name}:`)) ?? '';
const publish = job('publish');
need(publish !== '', 'no publish job');
need(/^    needs: wheels$/m.test(publish), 'publish must need the wheels job');
need(/^    if: startsWith\(github\.ref, 'refs\/tags\/py-v'\)$/m.test(publish), 'publish must run only on refs/tags/py-v');
need(/^      name: pypi$/m.test(publish), 'publish environment must be pypi');
need(/^      url: https:\/\/pypi\.org\/p\/pyrmathplatesshells$/m.test(publish), 'publish environment url is wrong');
need(/pypa\/gh-action-pypi-publish@[a-f0-9]{40} # v/.test(publish), 'publish must use pypa/gh-action-pypi-publish');
need(/packages-dir: dist/.test(publish), 'publish must set packages-dir: dist');
need(/python\/pyproject\.toml/.test(publish) && /GITHUB_REF_NAME#py-v/.test(publish), 'publish must check the version against the tag');
need(/pattern: wheels-\*/.test(publish), 'publish must download the wheels-* artifacts');
need(/pyrmathplatesshells-\*\)/.test(publish), 'publish must check the dist file names');
for (const block of jobs) {
  const name = block.split(':', 1)[0];
  if (name !== 'publish' && /id-token:/.test(block)) problems.push(`job ${name} has id-token`);
}
need(/^    permissions:\n      id-token: write\n      contents: read$/m.test(publish), 'publish must set id-token: write and contents: read');
need(!/secrets\.|PYPI_|password/i.test(publish), 'publish must use no token or secret');
for (const build of jobs.filter((j) => !j.startsWith('publish:'))) {
  need(!/^\s*(?:-\s*)?uses\s*:.*gh-action-pypi-publish/m.test(build), 'the upload action must only be in publish');
}
for (const line of text.split(/\r?\n/)) {
  if (/^\s*(?:-\s*)?uses\s*:/.test(line) && !/@[a-f0-9]{40} # \S/.test(line)) problems.push(`action not pinned to a 40-hex commit: ${line.trim()}`);
}
if (problems.length > 0) {
  for (const problem of problems) console.error(`gate: ERROR: ${file}: ${problem}`);
  process.exitCode = 1;
}
JS

step "workflows: dtolnay/rust-toolchain by commit id has a toolchain input; Linux before script makes a folder only with a chmod (standard-library check)"
python3 -I tools/check_wheels_workflow.py --self-test
python3 -I tools/check_wheels_workflow.py .github/workflows

step "release files: CITATION.cff and .zenodo.json"
python3 -I <<'PY'
import json
import pathlib
import re
import sys


def require(condition, message):
    if not condition:
        raise ValueError(message)


def cff_scalar(text, key):
    values = re.findall(rf"^{key}:\s*(.*?)\s*$", text, re.MULTILINE)
    require(len(values) == 1, f"CITATION.cff needs one {key}")
    value = values[0]
    return json.loads(value) if value.startswith('"') else value


try:
    citation = pathlib.Path("CITATION.cff").read_text(encoding="utf-8")
    zenodo = json.loads(pathlib.Path(".zenodo.json").read_text(encoding="utf-8"))
    require(cff_scalar(citation, "cff-version") == "1.2.0", "CFF version must be 1.2.0")
    title = cff_scalar(citation, "title")
    require(isinstance(title, str) and bool(title), "CFF title must not be empty")
    require(cff_scalar(citation, "license") == "MIT OR Apache-2.0", "CFF license mismatch")
    for field, value in re.findall(
        r'^\s*(?:-\s*)?(orcid|doi|date-released)\s*:\s*(.*?)\s*$',
        citation, re.MULTILINE,
    ):
        require(value == '""', f"CITATION.cff {field} must be absent or an empty string")
    require(isinstance(zenodo, dict), ".zenodo.json must be an object")
    require(zenodo.get("title") == title, "release titles must match")
    require(zenodo.get("license") == "MIT OR Apache-2.0", "Zenodo license mismatch")
    for field in ("doi", "publication_date"):
        require(zenodo.get(field) == "", f"Zenodo {field} must be an empty string")
    creators = zenodo.get("creators")
    require(isinstance(creators, list) and bool(creators), "Zenodo needs creators")
    for creator in creators:
        require(isinstance(creator, dict) and creator.get("orcid") == "",
                "each Zenodo creator orcid must be an empty string")
except (OSError, ValueError, TypeError) as error:
    sys.exit(f"gate: ERROR: release files: {error}")
print("release files: ok")
PY

step "crates.io package: file list and size"
python3 -I <<'PY'
import os
import pathlib
import subprocess
import sys
import tarfile
import tempfile

ALLOWED = ("Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
           "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md",
           "CITATION.cff")
FOLDERS = ("src/", "tests/", "examples/")
# Extra paths of the Cargo.toml include list (a folder ends in "/"). Step 1 added none.
EXTRA = ()
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def allowed(path):
    if path in ALLOWED or path.startswith(FOLDERS):
        return True
    return any(path == e or (e.endswith("/") and path.startswith(e)) for e in EXTRA)


def fail(message):
    sys.exit(f"gate: ERROR: crates.io package: {message}")


try:
    listing = subprocess.run(["cargo", "package", "--list", "--allow-dirty", "--offline"],
                             capture_output=True, text=True, check=False)
except OSError as error:
    fail(f"cannot run cargo package --list: {error}")
if listing.returncode != 0:
    fail(f"cargo package --list failed (exit {listing.returncode}): {listing.stderr.strip()}")
paths = [line.strip() for line in listing.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if pathlib.Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.unlink(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: unpack it and run its tests as a user gets them (no python3, node or git)"
python3 -I - "$PWD" <<'PY'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = sys.argv[1]
CRATE = "ricemath-plates-shells"


def fail(message):
    sys.exit(f"gate: ERROR: package test: {message}")


def run(args, **kw):
    return subprocess.run(args, capture_output=True, text=True, check=False, **kw)


for old in glob.glob(os.path.join(repo, "target", "package", CRATE + "-*.crate")):
    os.unlink(old)
PATCH = ["--config", 'patch.crates-io.ricemath-core.path="vendor/generated/num-core"']
packed = run(["cargo", "package", "--no-verify", "--allow-dirty", "--offline"] + PATCH, cwd=repo)
work = tempfile.mkdtemp(prefix="plates-package-test-")
try:
    if packed.returncode != 0:
        fail(f"cargo package failed: {packed.stderr.strip()}")
    crates = glob.glob(os.path.join(repo, "target", "package", CRATE + "-*.crate"))
    if len(crates) != 1:
        fail(f"expected exactly one .crate file, found {len(crates)}")
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(work)
    dirs = glob.glob(os.path.join(work, CRATE + "-*"))
    if len(dirs) != 1:
        fail("the package has no single top folder")
    # This copy is only for this test: ricemath-core 0.1.3 is not on crates.io yet.
    shutil.copytree(os.path.join(repo, "vendor", "generated", "num-core"),
                    os.path.join(dirs[0], "vendor", "generated", "num-core"))
    bindir = os.path.join(work, "bin")
    os.mkdir(bindir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bindir, tool))
    for tool in ("python3", "node", "git"):
        path = os.path.join(bindir, tool)
        with open(path, "w") as handle:
            handle.write(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        os.chmod(path, 0o755)
    env = dict(os.environ)
    env["PATH"] = bindir
    env["CARGO_TARGET_DIR"] = os.path.join(repo, "target", "package-test")
    # The unpack folder changes each run and tests read env!("CARGO_MANIFEST_DIR"): drop stale builds.
    shutil.rmtree(env["CARGO_TARGET_DIR"], ignore_errors=True)
    env["CARGO_HOME"] = os.environ.get("CARGO_HOME", os.path.expanduser("~/.cargo"))
    env["RUSTUP_HOME"] = os.environ.get("RUSTUP_HOME", os.path.expanduser("~/.rustup"))
    result = run(["cargo", "test", "--offline"] + PATCH, cwd=dirs[0], env=env)
    if result.returncode != 0:
        sys.stdout.write(result.stdout)
        sys.stderr.write(result.stderr)
        fail(f"cargo test failed in the unpacked package (exit {result.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", result.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        fail("no test ran in the unpacked package")
finally:
    shutil.rmtree(work, ignore_errors=True)
PY

step "user pages: functions.md and pages with the user-page line (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "package install commands do not pin the placeholder version (standard-library check)"
python3 -I tools/check_registry_install_lines.py --self-test
python3 -I tools/check_registry_install_lines.py

step "user pages do not say a package is absent from NuGet, Maven Central, npm, CPAN, PyPI or crates.io (standard-library check)"
python3 -I tools/check_registry_absent.py --self-test
python3 -I tools/check_registry_absent.py

step "user text has no plan row, task name or Row/task before a task name (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public item is in a spec, each spec names a module (standard-library check)"
python3 -I tools/check_specs.py

step "source and method register of the public functions (standard-library check)"
python3 -I tests/bibliography/test_bibliography.py
python3 -I tools/bibliography.py --check

step "checked copy of ricemath-core matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
node --test tools/lint/check-lints.test.mjs
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "every public function has Usage, Examples, See also (and Errors) rustdoc sections"
python3 -I tools/lint/check_fn_docs.py
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No C files to check"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
for f in $(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true); do node --check "$f"; done
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then fail "old Python name prefix: rename to pyrmath"; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "Go binding test environment without HOME"
cargo test --offline --locked $J -p ricemath-plates-shells --test sverif go_environment_without_home -- --exact

step "cargo test"
cargo test --offline --locked $J --workspace

step "batch benchmark document and README checks"
cargo test --offline --locked $J --bench batch
cargo test --offline --locked $J --bench plain_calls

step "SIMD: AVX2, forced scalar, and no_std fallback"
cargo clippy --offline --locked $J --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --features simd
RICEMATH_PLATES_SHELLS_FORCE_SCALAR=1 cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "SIMD: ARM64 NEON clippy and batch tests under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="$qemu_aarch64 -L /usr/aarch64-linux-gnu"
node --test tests/gate-neon.mjs
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --all-targets --features simd -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch
RICEMATH_PLATES_SHELLS_FORCE_SCALAR=1 cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet ./...)
for f in go/testdata/fixtures/*; do
  cmp -s "$f" "tests/fixtures/$(basename "$f")" || fail "$f differs from tests/fixtures/$(basename "$f")"
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then echo "$tool -l lists:"; echo "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck ./...)
# Another run on the same machine holds the golangci-lint lock: wait for it, do not fail.
# The default cache is under $HOME, which a gate runner may not be able to write: use target/.
export GOLANGCI_LINT_CACHE="${GOLANGCI_LINT_CACHE:-$PWD/target/golangci-lint-cache}"
(cd go&& golangci-lint run --allow-serial-runners ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
tmp=$(mktemp -d)
cp -R go "$tmp/go"
(cd "$tmp/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
  && test "$(go list -m)" = ricemath.com/plates-shells \
  && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$tmp"

step "Ada: Version equals Cargo.toml"
cargo_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
grep -q "Version : constant String := \"$cargo_version\"" ada/src/ricemath_plates_shells.ads
grep -q "^version = \"$cargo_version\"" ada/alire.toml

ada_obj="$PWD/target/ada"
# The gnatcheck wrapper lives in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
fi
# The installed AUnit project (/usr/share/gpr/aunit.gpr) needs only this folder.
if [ -d /usr/share/gpr ]; then
  export GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
fi
step "Ada: build, warnings are errors"
if command -v gprbuild >/dev/null 2>&1; then
  RICEMATH_ADA_OBJ="$ada_obj" gprbuild -p -q -P ada/ricemath_plates_shells.gpr
else
  require_tool gprbuild
fi
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  RICEMATH_ADA_OBJ="$ada_obj" gnatformat --check -P ada/ricemath_plates_shells.gpr
else
  require_tool gnatformat
fi
step "Ada: gnatcheck"
if command -v gnatcheck >/dev/null 2>&1; then
  # gnatcheck -q prints nothing on a finding; its findings go to gnatcheck.out in the object folder.
  # Remove an old report first, so that this run cannot print findings of an earlier run.
  gnatcheck_report="$ada_obj/gnatcheck.out"
  if [ -f "$gnatcheck_report" ]; then rm -- "$gnatcheck_report"; fi
  if ! gnatcheck_console=$(RICEMATH_ADA_OBJ="$ada_obj" gnatcheck -q -P ada/ricemath_plates_shells.gpr -rules -from="$PWD/ada/gnatcheck.rules" 2>&1); then
    gnatcheck_findings=""
    if [ -f "$gnatcheck_report" ]; then
      gnatcheck_findings=$(grep -E ':[0-9]+:[0-9]+' "$gnatcheck_report" || true)
    fi
    if [ -n "$gnatcheck_findings" ]; then
      printf '%s\n' "$gnatcheck_findings"
    else
      printf 'gnatcheck: no finding with a file, line and column in %s\n' "$gnatcheck_report"
      printf '%s\n' "$gnatcheck_console"
    fi
    fail "gnatcheck found a rule violation (report: $gnatcheck_report)"
  fi
else
  require_tool gnatcheck
fi
step "Ada: gnatprove level 2, silver"
if command -v gnatprove >/dev/null 2>&1; then
  RICEMATH_ADA_OBJ="$ada_obj" gnatprove -P ada/ricemath_plates_shells.gpr --level=2 --mode=silver -q
else
  require_tool gnatprove
fi
step "Ada pages name the C library where a package imports C"
python3 -I tools/check_ada_c_library.py --self-test
python3 -I tools/check_ada_c_library.py
step "Ada: AUnit tests (Float and Long_Float)"
if command -v gprbuild >/dev/null 2>&1; then
  if [ ! -f /usr/share/gpr/aunit.gpr ]; then fail "MISSING TOOL: AUnit (/usr/share/gpr/aunit.gpr)"; fi
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  RICEMATH_CAPI_LIB="$PWD/target/release" RICEMATH_ADA_OBJ="$ada_obj" gprbuild -p -q -P ada/ricemath_plates_shells_tests.gpr
  "$ada_obj/tests/test_runner"
else
  require_tool gprbuild
fi
step "Ada: the build left no file under ada/"
if git status --porcelain --untracked-files=all -- ada | grep -E '\.(ali|o|obj)$|/obj/|/gnatprove/'; then fail "build left files under ada/"; fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-plates-shells-capi
mkdir -p target/capi

step "Java: release 22, all compiler warnings are errors"
for java_tool in javac java javadoc jar; do
  require_tool "$java_tool"
done
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/platesshells/*.java java/src/test/java/com/ricemath/platesshells/*.java
bash -n java/ci-jdk.sh
step "Java: Maven metadata and version (offline XML check)"
python3 -I java/check_pom.py
step "Java: bundled jar replay without a native property or library path"
java_platform="linux-$(uname -m)"
mkdir -p "target/java/bundle/native/$java_platform" target/java/bundle/META-INF
cp target/release/libricemath_plates_shells_capi.so "target/java/bundle/native/$java_platform/"
cp LICENSE-MIT LICENSE-APACHE NOTICE target/java/bundle/META-INF/
jar --create --file target/java/ricemath-plates-shells.jar -C target/java/classes com/ricemath/platesshells -C target/java/bundle .
env -u RICEMATH_PLATES_SHELLS_LIB -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS java --enable-native-access=ALL-UNNAMED -Djava.library.path= -cp target/java/ricemath-plates-shells.jar com.ricemath.platesshells.BindingTest
step "Java: loader paths and runnable user page"
java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.platesshells.LoaderTest "$PWD/target/release/libricemath_plates_shells_capi.so"
java --enable-native-access=ALL-UNNAMED -cp target/java/classes com.ricemath.platesshells.PageTest "$PWD/target/release/libricemath_plates_shells_capi.so"
step "Java: uncertain overloads replay the reference table"
java --enable-native-access=ALL-UNNAMED -Dricemath.plates-shells.lib="$PWD/target/release/libricemath_plates_shells_capi.so" -cp target/java/classes com.ricemath.platesshells.UncertainTest tests/data/uncertain_reference.tsv
step "Java: javadoc with no warnings"
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/api java/src/main/java/com/ricemath/platesshells/*.java

step "C#: restore with no package source, build, format check, replay tests"
require_tool dotnet
dotnet restore csharp/tests/RiceMath.PlatesShells.Tests.csproj -nologo
dotnet build csharp/tests/RiceMath.PlatesShells.Tests.csproj --no-restore -nologo
dotnet format csharp/tests/RiceMath.PlatesShells.Tests.csproj --verify-no-changes --no-restore
RICEMATH_PLATES_SHELLS_LIB="$PWD/target/release/libricemath_plates_shells_capi.so" dotnet run --project csharp/tests/RiceMath.PlatesShells.Tests.csproj --no-build --no-restore

step "C#: pack for this platform, check metadata, replay from the local package only"
bash csharp/pack.sh
python3 -I csharp/check_nupkg.py

step "C library: header names equal the exported symbols"
grep -ohE 'rm_platesshells_[a-z0-9_]+\(' capi/include/ricemath_platesshells.h capi/include/ricemath_platesshells_uncertain.h | tr -d '(' | sort > target/capi/declared.txt
nm -D --defined-only target/release/libricemath_plates_shells_capi.so | awk '{print $3}' | grep '^rm_platesshells_' | sort > target/capi/exported.txt
diff -u target/capi/declared.txt target/capi/exported.txt
step "C library: header is valid C99 and C++11"
printf '#include "ricemath_platesshells.h"\nint main(void) { return 0; }\n' > target/capi/header_check.c
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only target/capi/header_check.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -fsyntax-only -x c++ target/capi/header_check.c

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_plates_shells_capi.a -ldl -lpthread -lm -o target/capi/smoke && target/capi/smoke

step "C library: uncertain header and C test"
python3 -I tools/gen_capi_uncertain.py --check
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests capi/tests/uncertain.c target/release/libricemath_plates_shells_capi.a -ldl -lpthread -lm -o target/capi/uncertain && target/capi/uncertain tests/data/uncertain_reference.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests -fsyntax-only capi/tests/uncertain_header.c
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests -fsyntax-only -x c++ capi/tests/uncertain_header.c
step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_plates_shells_capi.a -ldl -lpthread -lm -o target/capi/example-static
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_plates_shells_capi -Wl,-rpath,"$PWD/target/release" -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example-expected.txt
test -s target/capi/example-expected.txt
target/capi/example-static > target/capi/example-static.txt
target/capi/example-shared > target/capi/example-shared.txt
diff -u target/capi/example-expected.txt target/capi/example-static.txt
diff -u target/capi/example-expected.txt target/capi/example-shared.txt

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-plates-shells-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_plates_shells_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-plates-shells-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_plates_shells_wasm.wasm > target/wasm/example.txt
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marked = 1; next }
  marked && $0 == "```text" { block = 1; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example-expected.txt
test -s target/wasm/example-expected.txt
diff -u target/wasm/example-expected.txt target/wasm/example.txt

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml --select ALL python
ruff format --config tools/lint/ruff.toml --check python
step "Python: public package type completeness (pyright)"
require_tool pyright
PYTHONPATH=python pyright --verifytypes pyrmathplatesshells --ignoreexternal
step "pyo3 package python/pyo3 (outside the workspace): fmt, clippy -D warnings, build"
cargo fmt --manifest-path python/pyo3/Cargo.toml --check
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --all-targets -- -D warnings
cargo build --offline --locked $J --release --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
step "Python: package tests under pytest (ctypes over the C library, and the pyo3 module)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-plates-shells-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_PLATES_SHELLS_LIB="$PWD/target/release/libricemath_plates_shells_capi.so" RICEMATH_PLATES_SHELLS_PYO3="$PWD/target/pyo3/release/lib_native_pyo3.so" RICEMATH_PLATES_SHELLS_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
step "python/pyproject.toml version equals the root Cargo.toml version"
version_re='^version = "(.*)"$'
read_version() { local l; while IFS= read -r l; do if [[ $l =~ $version_re ]]; then printf '%s' "${BASH_REMATCH[1]}"; return; fi; done <"$1"; }
crate_version=$(read_version "${GATE_CRATE_TOML:-Cargo.toml}")
py_version=$(read_version "${GATE_PYPROJECT_TOML:-python/pyproject.toml}")
[[ -n $crate_version && $crate_version == "$py_version" ]] || fail "python version '$py_version' differs from crate version '$crate_version'"

step "MATLAB/Octave: generated wrappers, lint, MEX build and all Octave tests"
python3 -I tools/matlab/gen_mex.py --check
mh_lint matlab
mkdir -p target/matlab
mkoctfile --mex -Wall -Wextra -Werror -Icapi/include -Imatlab/generated \
  -o target/matlab/ricemath_platesshells_mex matlab/src/mex_core.c \
  target/release/libricemath_plates_shells_capi.a -lm
RICEMATH_PLATES_SHELLS_RESULTS="$PWD/target/python/fixture_results.tsv" \
  octave --no-gui --quiet --eval "addpath(fullfile(pwd, 'matlab/src'), fullfile(pwd, 'matlab/generated'), fullfile(pwd, 'matlab/tests'), fullfile(pwd, 'target/matlab')); assert(run_tests() == 0);"

step "Python: wheel built with maturin (pyo3 module and ctypes layer), install and replay"
require_tool maturin
rm -rf target/wheels target/wheel-venv target/wheel-run python/pyrmathplatesshells/_lib
mkdir -p python/pyrmathplatesshells/_lib
cp target/release/libricemath_plates_shells_capi.so python/pyrmathplatesshells/_lib/
bash tools/python/stage_licences.sh
(cd python && maturin build --quiet --release --offline --locked -j 2 --target-dir ../target/pyo3 --out ../target/wheels)
rm -rf python/pyrmathplatesshells/_lib
rm -f python/LICENSE-MIT python/LICENSE-APACHE python/NOTICE
mapfile -t wheels < <(find target/wheels -maxdepth 1 -name 'pyrmathplatesshells-*.whl' | sort)
[[ ${#wheels[@]} -eq 1 ]] || fail "expected exactly one pyrmathplatesshells wheel, found ${#wheels[@]}"
python3 -I tools/python/check_wheel_licences.py target/wheels
case ${wheels[0]##*/} in
  pyrmathplatesshells-0.1.2-cp311-abi3-*.whl) ;;
  *) fail "wheel ${wheels[0]} is not pyrmathplatesshells-0.1.2-cp311-abi3-<platform>" ;;
esac
python3 -m venv --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --no-deps --no-index -q "${wheels[0]}"
python3 -I - "${wheels[0]}" <<'PY'
import pathlib
import sys
import zipfile

wheel = sys.argv[1]
with zipfile.ZipFile(wheel) as archive:
    names = archive.namelist()
for name in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
    inside = [n for n in names if n.endswith(".dist-info/licenses/" + name)]
    if len(inside) != 1:
        sys.exit(f"wheel has {len(inside)} copies of {name}, expected one")
    with zipfile.ZipFile(wheel) as archive:
        data = archive.read(inside[0])
    if data != pathlib.Path(name).read_bytes():
        sys.exit(f"wheel copy of {name} differs from the root file")
PY
mkdir -p target/wheel-run
repo=$PWD
(
  cd target/wheel-run
  # The wheel step must replay through the installed pyo3 module: a skip is an error here.
  env -u RICEMATH_PLATES_SHELLS_LIB -u RICEMATH_PLATES_SHELLS_PYO3 -u PYTHONPATH PYTHONDONTWRITEBYTECODE=1 \
    RICEMATH_PLATES_SHELLS_RESULTS="$repo/target/python/fixture_results.tsv" \
    RICEMATH_PLATES_SHELLS_WHEEL="$repo/${wheels[0]}" RICEMATH_PLATES_SHELLS_REQUIRE_PYO3=1 \
    "$repo/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib \
    "$repo/python/tests/test_replay.py" "$repo/python/tests/test_wheel.py"
)

step "Python: keep.rs lists each exported C function (generated from the headers)"
python3 -I tools/gen_keep.py --check

step "Python: source package holds the Rust sources and no built file; install with no C library, replay"
rm -rf target/sdist
(cd python && maturin sdist --out ../target/sdist)
python3 -I - target/sdist <<'PY'
import pathlib
import sys
import tarfile

archives = sorted(pathlib.Path(sys.argv[1]).glob("pyrmathplatesshells-*.tar.gz"))
if len(archives) != 1:
    sys.exit(f"expected one source package, found {len(archives)}")
with tarfile.open(archives[0]) as archive:
    names = archive.getnames()
top = names[0].split("/", 1)[0]
need = ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
        "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
        "python/pyo3/src/keep.rs", "vendor/generated/num-core/Cargo.toml",
        "LICENSE-MIT", "LICENSE-APACHE")
missing = [item for item in need if f"{top}/{item}" not in names]
built = [n for n in names if n.lower().endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if missing or built:
    sys.exit(f"source package: missing {missing}, built files {built}")
PY
bash tools/python/sdist_install_check.sh target/sdist target/python/fixture_results.tsv

step "Python: the free-threaded feature checks with the normal Python"
(cd python/pyo3 && cargo check --offline --locked --quiet --no-default-features --features free-threaded)

mapfile -t perl_files < <(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in "${perl_files[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if ! pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"
      exit 1
    fi
    printf '%s\n' "$pod_output"
    if printf '%s\n' "$pod_output" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then exit 1; fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perl -ne '
  if (/##\s*no\s+critic\b/ &&
      !/## no critic \([A-Za-z]\w*(?:::\w+)*(?:[ ,]+[A-Za-z]\w*(?:::\w+)*)*\) -- \S/) {
    print STDERR "$ARGV:$.: unnamed Perl lint exception or missing reason\n";
    $bad = 1;
  }
  END { exit($bad ? 1 : 0) }
' "${perl_files[@]}"
perlcritic --profile perl/.perlcriticrc "${perl_files[@]}"

step "Perl: perltidy -st shows no change"
for f in "${perl_files[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-plates-shells-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-plates-shells-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_PLATES_SHELLS_LIB="$PWD/target/release/libricemath_plates_shells_capi.so" RICEMATH_PLATES_SHELLS_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball test"
(
  repo="$PWD"
  src_tmp=$(mktemp -d)
  out_tmp=$(mktemp -d)
  # Temporary build trees are outside the checkout and are left for the runner to clean.
  cp -R perl/. "$src_tmp/"
  cd "$src_tmp"
  perl Makefile.PL
  make distcheck
  make dist
  tar -xzf Math-RiceMath-PlatesShells-v0.1.2.tar.gz -C "$out_tmp"
  cd "$out_tmp"/Math-RiceMath-PlatesShells-v0.1.2
  perl Makefile.PL
  unset RICEMATH_PLATES_SHELLS_RESULTS
  case "$(uname -s)" in
    Darwin) native_name=libricemath_plates_shells_capi.dylib ;;
    MINGW*|MSYS*|CYGWIN*) native_name=ricemath_plates_shells_capi.dll ;;
    *) native_name=libricemath_plates_shells_capi.so ;;
  esac
  RICEMATH_PLATES_SHELLS_LIB="$repo/target/release/$native_name" make test
)

step "R: build the package, replay the fixtures and run the testthat tests (r/)"
bash r/tools/check.sh

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"; PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  require_tool node
  node excel/tools/addin.mjs functions-json --check
else
  echo "No check: excel/tools/addin.mjs does not exist yet"
fi

step "Excel: tsc --strict --noEmit"
require_tool tsc
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "MISSING TOOL: @types/node"
tsc --noEmit --strict --target ES2022 --module ESNext --moduleResolution Bundler --allowImportingTsExtensions --erasableSyntaxOnly --verbatimModuleSyntax --noUncheckedIndexedAccess --skipLibCheck --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
require_tool eslint
require_tool prettier
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "MISSING TOOL: typescript-eslint"
if grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE 'eslint-disable-next-line [@A-Za-z0-9/_-]+ -- [^ ]'; then
  fail "eslint-disable without a rule and a reason (see lines above)"
fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  require_tool node
  node excel/tools/addin.mjs check-manifest
else
  echo "No check: excel/manifest.xml does not exist yet"
fi

step "Excel: custom functions under Node over the wasm module"
require_tool node
[ -f target/wasm/ricemath_plates_shells_wasm.wasm ] || fail "required target file target/wasm/ricemath_plates_shells_wasm.wasm is missing"
RICEMATH_PLATES_SHELLS_WASM="$PWD/target/wasm/ricemath_plates_shells_wasm.wasm" RICEMATH_PLATES_SHELLS_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  require_tool tsc
  node excel/tools/addin.mjs build target/excel/dist
else
  echo "No check: excel/tools/addin.mjs does not exist yet"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-plates-shells-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-plates-shells-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_plates_shells_capi.a"
$XLL_CC $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_platesshells.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_INCLUDE=$($XLL_CC -print-sysroot)/usr/x86_64-w64-mingw32/include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c -- --target=x86_64-w64-mingw32 -std=c11 -isystem "$XLL_INCLUDE" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/replay.c excel-xll/tests/docs.c excel-xll/tests/uncertain.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-plates-shells-wasm --example fixture_results > target/xll/fixture_results.tsv
mkdir -p target/xll/runtime target/xll/tmp
chmod 700 target/xll/runtime
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" XDG_RUNTIME_DIR="$PWD/target/xll/runtime" TMPDIR="$PWD/target/xll/tmp" TMP="$PWD/target/xll/tmp" TEMP="$PWD/target/xll/tmp" wine target/xll/harness.exe target/xll/ricemath_platesshells.xll target/xll/fixture_results.tsv tests/fixtures

cobc_major=$(cobc --version | sed -n '1s/.* \([0-9][0-9]*\)\..*/\1/p')
[ "${cobc_major:-0}" -ge 3 ] || fail "cobc must be GnuCOBOL 3 or later"
step "COBOL: build over the C library, replay the fixtures, run the example"
cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
bash cobol/tests/run.sh
step "COBOL: the build left no file under cobol/"
if git status --porcelain --untracked-files=all -- cobol | grep -E '\.(o|c\.l\.h|c\.h|c)$' | grep -v 'cobol/tests/shim.c'; then fail "build left files under cobol/"; fi
step "Fortran: fpm build and tests over the C library (fortran/)"
mkdir -p target/fortran
cargo run --offline --locked $J --quiet -p ricemath-plates-shells-wasm --example fixture_results > target/fortran/fixture_results.tsv
(
  cd fortran
  RICEMATH_PLATES_SHELLS_RESULTS="$OLDPWD/target/fortran/fixture_results.tsv" \
    fpm test --flag "-Wall -Wextra -Werror -std=f2018" \
    --link-flag "-L$OLDPWD/target/release -Wl,-rpath,$OLDPWD/target/release"
)
step "Fortran: the build left no file under fortran/"
if git status --porcelain --untracked-files=all -- fortran | grep -E '/build/|\.(mod|o)$'; then fail "build left files under fortran/"; fi

step "Tracked files: no scratch or build output is tracked"
SCRATCH_PATTERN='(^|/)[^/]*\.(orig|tmp)$|(^|/)\.grok-write-|(^|/)\.scratch[^/]*/|^perl/blib/|^perl/pm_to_blib|^perl/MYMETA\.|^python/build/|(^|/)obj/|\.(o|so|a|dll|exe|class|pyc)$'
if git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  listed=$(git ls-files)
else
  listed=$(find . -type f -not -path './target/*' -not -path './.git/*' | sed 's|^\./||')
fi
scratch=$(printf '%s\n' "$listed" | grep -E "$SCRATCH_PATTERN" || true)
if [ -n "$scratch" ]; then
  printf '%s\n' "$scratch" >&2
  fail "tracked scratch or build files are listed above; git rm them and add a pattern to .gitignore"
fi

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
