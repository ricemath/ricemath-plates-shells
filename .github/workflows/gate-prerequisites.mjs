import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");
const tools = ["c++", "cargo", "cc", "dotnet", "cobc", "clang-tidy", "cppcheck", "fpm", "g++", "gcc", "gfortran", "go",
  "gofumpt", "goimports", "golangci-lint", "nm", "node", "octave", "mkoctfile", "mh_lint", "perl", "perlcritic",
  "perltidy", "prove", "python3", "R", "Rscript", "ruff", "rustup", "staticcheck", "tsc", "qemu-aarch64", "aarch64-linux-gnu-gcc", "wine", "x86_64-w64-mingw32-gcc"];
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "aarch64-unknown-linux-gnu", "x86_64-pc-windows-gnu"];

function runGate({ missing, target, rustupFails, module, component, workflow } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "plates-gate-"));
  try {
    const bin = join(dir, "bin");
    mkdirSync(bin);
    mkdirSync(join(dir, "tools"));
    writeFileSync(join(dir, "tools/gate.sh"), gate);
    writeFileSync(join(dir, "tools/check_macos_runners.mjs"), readFileSync(join(root, "tools/check_macos_runners.mjs")));
    symlinkSync("/bin/dirname", join(bin, "dirname"));
    const scripts = {
      cargo: `if [ "$2" = --version ]; then
  [ "$1" != "$MISSING_COMPONENT" ]
else
  echo "unexpected cargo invocation" >&2
  exit 73
fi`,
      rustup: rustupFails ? "exit 9" : `printf "%s\\n" "${targets.filter(t => t !== target).join("\n")}"`,
      perl: `[ "$1" != "-M$MISSING_MODULE" ]`,
      python3: `[ "$MISSING_MODULE" != pytest ]`,
      node: `if [ "$1" = --test ]; then exit 0; fi\nexec "$REAL_NODE" "$@"`,
    };
    for (const tool of tools) {
      if (tool !== missing) {
        writeFileSync(join(bin, tool), `#!/bin/bash\n${scripts[tool] ?? "exit 0"}\n`, { mode: 0o755 });
      }
    }
    if (workflow !== undefined) {
      mkdirSync(join(dir, ".github/workflows"), { recursive: true });
      writeFileSync(join(dir, ".github/workflows/ci.yml"), workflow);
    }
    return spawnSync("/bin/bash", ["tools/gate.sh"], {
      cwd: dir,
      env: { HOME: dir, PATH: bin, REAL_NODE: process.execPath,
        MISSING_MODULE: module ?? "", MISSING_COMPONENT: component ?? "" },
      encoding: "utf8", timeout: 5000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function assertFailure(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} stops before cargo`, () => {
    assertFailure(runGate({ missing: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing Rust target ${target}`, () => {
    assertFailure(runGate({ target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test("rustup failure is reported", () => {
  assertFailure(runGate({ rustupFails: true }), "cannot list installed Rust targets");
});
for (const module of ["FFI::Platypus", "Test2::V0", "pytest"]) {
  test(`missing module ${module}`, () => {
    assertFailure(runGate({ module }),
      `required ${module === "pytest" ? "Python" : "Perl"} module ${module} is missing`);
  });
}
for (const [component, name] of [["fmt", "rustfmt"], ["clippy", "clippy"]]) {
  test(`missing Rust component ${name}`, () => {
    assertFailure(runGate({ component }), `required Rust component ${name} is not installed`);
  });
}
for (const workflow of ["steps:\n  - uses: actions/checkout@v4\n",
  "steps:\n  - uses: actions/checkout@0123456789012345678901234567890123456789\n"]) {
  test(`reject unpinned or unannotated action: ${workflow.trim()}`, () => {
    assertFailure(runGate({ workflow }), "workflow action is not pinned by full commit hash");
  });
}
for (const [name, workflow] of [
  ["no workflows", undefined],
  ["pinned action", "steps:\n  - uses: actions/checkout@0123456789abcdef0123456789abcdef01234567 # v4\n"],
  ["pinned nested action", "steps:\n  - uses: owner/repo/path@ABCDEF0123456789ABCDEF0123456789ABCDEF01 # v1\n"],
]) {
  test(`${name} passes prerequisites and workflow validation`, () => {
    const result = runGate({ workflow });
    assert.ifError(result.error);
    assert.equal(result.status, 73, result.stdout + result.stderr);
    assert.match(result.stderr, /unexpected cargo invocation/);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|gate: ERROR:/);
    assert.match(result.stdout, /workflow actions are pinned by full commit hash/);
  });
}


test("only the repository-file guard can skip a step", () => {
  assert.deepEqual(gate.split("\n").filter(line => line.includes("SKIPPED")),
    ['if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"',
      '  echo "SKIPPED: gprbuild"',
      '  echo "SKIPPED: gnatformat"',
      '  echo "SKIPPED: gnatcheck"',
      '  echo "SKIPPED: gnatprove"',
      '  echo "SKIPPED: AUnit"',
      '  echo "SKIPPED: excel/tools/addin.mjs does not exist yet"',
      '  echo "SKIPPED: excel/manifest.xml does not exist yet"',
      '  echo "SKIPPED: excel/tools/addin.mjs does not exist yet"']);
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b/);
  assert.equal((gate.match(/rustup target list/g) ?? []).length, 1);
});

function runReleaseCheck(changes = {}) {
  const match = gate.match(/step "release files: CITATION\.cff and \.zenodo\.json"\npython3 -I <<'PY'\n([\s\S]*?)\nPY/);
  assert.ok(match, "gate must contain the isolated release-file check");
  const dir = mkdtempSync(join(tmpdir(), "plates-release-"));
  try {
    for (const file of ["CITATION.cff", ".zenodo.json"]) {
      writeFileSync(join(dir, file), changes[file] ?? readFileSync(join(root, file), "utf8"));
    }
    return spawnSync("python3", ["-I", "-c", match[1]], {
      cwd: dir, encoding: "utf8", timeout: 5000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test("real release files pass with empty owner fields", () => {
  const result = runReleaseCheck();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const [name, changes] of [
  ["CITATION doi", { "CITATION.cff": () => readFileSync(join(root, "CITATION.cff"), "utf8") + '\ndoi: "filled"\n' }],
  ["Zenodo doi", { ".zenodo.json": () => JSON.stringify({ ...JSON.parse(readFileSync(join(root, ".zenodo.json"), "utf8")), doi: "filled" }) }],
]) {
  test(`release files reject filled ${name}`, () => {
    const result = runReleaseCheck(Object.fromEntries(
      Object.entries(changes).map(([file, contents]) => [file, contents()])));
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}

test("CI runs the setup, prerequisite tests and gate on push and pull request", () => {
  const workflow = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04/);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
  const actions = workflow.split("\n").filter(line => /\buses:/.test(line));
  assert.equal(actions.length, 1);
  for (const action of actions) {
    assert.match(action, /uses: [\w./-]+@[a-f0-9]{40} # \S+/);
  }
});

test("Given ci.yml, when the gate job is read, then it runs in the image by sha256 digest", () => {
  const workflow = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.match(workflow, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[a-f0-9]{64}$/m);
  assert.ok(workflow.includes("ghcr.io/ricemath/ricemath-gate@sha256:a4e8213b5523a5cd964912e30b0a91e267bc463c813272a43bc2542c72945046"));
  assert.doesNotMatch(workflow, /setup-node|setup-go|rust-toolchain|apt-get|rustup/);
});

test("Given ci.yml, when the checkout is read, then it fetches full history", () => {
  const workflow = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.match(workflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/);
});

test("Given ci.yml, when the gate job starts, then the workspace is a safe git directory", () => {
  const workflow = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  assert.match(workflow, /run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/);
});

for (const [name, file, change] of [
  ["malformed JSON", ".zenodo.json", () => "{"],
  ["non-object JSON", ".zenodo.json", () => "[]"],
  ["different title", ".zenodo.json", text => JSON.stringify({ ...JSON.parse(text), title: "different" })],
  ["wrong Zenodo license", ".zenodo.json", text => JSON.stringify({ ...JSON.parse(text), license: "MIT" })],
  ["filled publication date", ".zenodo.json", text => JSON.stringify({ ...JSON.parse(text), publication_date: "filled" })],
  ["filled creator ORCID", ".zenodo.json", text => JSON.stringify({ ...JSON.parse(text), creators: [{ name: "Rice, Kevin J.", orcid: "filled" }] })],
  ["missing creators", ".zenodo.json", text => JSON.stringify({ ...JSON.parse(text), creators: [] })],
  ["missing DOI", ".zenodo.json", text => { const value = JSON.parse(text); delete value.doi; return JSON.stringify(value); }],
  ["wrong CFF version", "CITATION.cff", text => text.replace("cff-version: 1.2.0", "cff-version: 1.1.0")],
  ["missing CFF title", "CITATION.cff", text => text.replace(/^title:.*\n/m, "")],
  ["wrong CFF license", "CITATION.cff", text => text.replace('license: "MIT OR Apache-2.0"', 'license: "MIT"')],
  ["filled CFF release date", "CITATION.cff", text => text + '\ndate-released: "filled"\n'],
  ["filled nested CFF ORCID", "CITATION.cff", text => text.replace('    given-names:', '    orcid: "filled"\n    given-names:')],
]) {
  test(`release files reject ${name}`, () => {
    const result = runReleaseCheck({ [file]: change(readFileSync(join(root, file), "utf8")) });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}

function runPackageCheck(stub) {
  const match = gate.match(/step "crates\.io package: file list and size"\npython3 -I <<'PY'\n([\s\S]*?)\nPY/);
  assert.ok(match, "gate must contain the crates.io package check");
  const dir = mkdtempSync(join(tmpdir(), "plates-package-"));
  try {
    const bin = join(dir, "bin");
    mkdirSync(bin);
    writeFileSync(join(dir, "list.txt"), stub.list ?? "");
    writeFileSync(join(bin, "cargo"), `#!/bin/bash\n${stub.script ?? `cat "${join(dir, "list.txt")}"`}\n`,
      { mode: 0o755 });
    return spawnSync("python3", ["-I", "-c", match[1]], {
      cwd: dir, encoding: "utf8", timeout: 5000,
      env: { PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

const packageList = (() => {
  const result = spawnSync("cargo", ["package", "--list", "--allow-dirty", "--offline"], {
    cwd: root, encoding: "utf8", timeout: 50000,
    env: { ...process.env, PATH: `${process.env.HOME}/.cargo/bin:${process.env.PATH}` },
  });
  return result.status === 0 ? result.stdout : null;
})();

test("crates.io package: the list of this repository passes", () => {
  assert.ok(packageList, "cargo package --list must succeed in the repository");
  const result = runPackageCheck({ list: packageList });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

for (const [name, change, message] of [
  ["an extra path", list => `${list}tools/gate.sh\n`, "path not allowed in the package: tools/gate.sh"],
  ["a missing LICENSE-MIT", list => list.replace(/^LICENSE-MIT\n/m, ""),
    "required path missing from the package: LICENSE-MIT"],
]) {
  test(`crates.io package: ${name} fails`, () => {
    assert.ok(packageList, "cargo package --list must succeed in the repository");
    const result = runPackageCheck({ list: change(packageList) });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(`gate: ERROR: crates.io package: ${message}`), result.stderr);
  });
}

test("crates.io package: a failing cargo fails", () => {
  const result = runPackageCheck({ script: "echo broken >&2; exit 1" });
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: crates\.io package: cargo package --list failed \(exit 1\): broken/);
});

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n\nenv:\n/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches:/);
  assert.match(workflow, /workflow_dispatch/);
  assert.equal((workflow.match(/secrets\./g) ?? []).length, 0);
  const [check, publish] = workflow.split(/^  publish-crate:\n/m);
  assert.ok(publish, "job publish-crate must exist");
  assert.match(check, /^  check:\n    runs-on: ubuntu-24\.04$/m);
  assert.doesNotMatch(check, /tools\/gate\.sh|gate-setup/);
  assert.match(check, /run: cargo test --workspace --locked --release[\s\S]*run: cargo package --locked/);
  assert.match(publish, /^    needs: check$/m);
  assert.match(publish, /^    environment: crates-io$/m);
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write\n    steps:/m);
  assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}[\s\S]*found=true[\s\S]*found=false/);
  assert.match(workflow, /LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-plates-shells/);
  assert.match(publish, /- run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  const actions = workflow.split("\n").filter(line => /\buses:/.test(line));
  assert.equal(actions.length, 5);
  for (const action of actions) {
    assert.match(action, /uses: [\w./-]+@[a-f0-9]{40} # \S+/);
    if (action.includes("actions/checkout")) assert.ok(ci.includes(action.trim()), `${action.trim()} must match ci.yml`);
  }
  assert.match(workflow, /^# Publishes to crates\.io when a v\* tag is pushed\./);
}

const releaseWorkflow = readFileSync(join(root, ".github/workflows/release.yml"), "utf8");

test("release workflow: tag trigger, organisation token once, pinned actions", () => {
  checkReleaseWorkflow(releaseWorkflow);
});

test("release workflow: the token at job level fails the check", () => {
  const changed = releaseWorkflow.replace("    environment: crates-io\n",
    "    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n");
  assert.notEqual(changed, releaseWorkflow);
  assert.throws(() => checkReleaseWorkflow(changed));
});

test("release workflow: the token in a second step fails the check", () => {
  const changed = releaseWorkflow.replace("      - name: Is this version on crates.io\n",
    "      - run: echo\n        env:\n          CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n      - name: Is this version on crates.io\n");
  assert.notEqual(changed, releaseWorkflow);
  assert.throws(() => checkReleaseWorkflow(changed));
});

test("CFF explicitly empty owner fields pass", () => {
  const citation = readFileSync(join(root, "CITATION.cff"), "utf8");
  const result = runReleaseCheck({ "CITATION.cff": citation + '\norcid: ""\ndoi: ""\ndate-released: ""\n' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

function runRunnerCheck(workflowText) {
  const dir = mkdtempSync(join(tmpdir(), "plates-runners-"));
  try {
    mkdirSync(join(dir, ".github/workflows"), { recursive: true });
    writeFileSync(join(dir, ".github/workflows/wheels.yml"), workflowText);
    return spawnSync(process.execPath, [join(root, "tools/check_macos_runners.mjs"), dir], { encoding: "utf8" });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test("macos runner check: a workflow naming macos-13 or macos-14 fails", () => {
  for (const name of ["macos-13", "macos-14"]) {
    const result = runRunnerCheck(`runs-on: ${name}\n`);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /retired macOS runner/);
  }
});

test("macos runner check: macos-15, macos-15-intel and macos-latest pass", () => {
  for (const name of ["macos-15", "macos-15-intel", "macos-latest"]) {
    const result = runRunnerCheck(`runs-on: ${name}\n`);
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
  }
});

test("macos runner check: the real repository passes", () => {
  const result = spawnSync(process.execPath, [join(root, "tools/check_macos_runners.mjs"), root], { encoding: "utf8" });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

// Execute setup with recorders. No installer or network command runs in this test.
function runSetup(setup, locks) {
  const dir = mkdtempSync(join(tmpdir(), "plates-setup-"));
  try {
    const folder = join(dir, ".github/workflows");
    const bin = join(dir, "bin");
    mkdirSync(folder, { recursive: true });
    mkdirSync(bin);
    writeFileSync(join(folder, "gate-setup.sh"), setup);
    symlinkSync("/bin/dirname", join(bin, "dirname"));
    const recorder = join(dir, "record.mjs");
    writeFileSync(recorder, `
const [command, ...args] = process.argv.slice(2);
if (command === "git") {
  process.stdout.write(JSON.parse(process.env.SETUP_LOCKS).join("\\n") + "\\n");
} else {
  console.log(JSON.stringify([command, ...args]));
}
`);
    for (const command of ["sudo", "rustup", "python3", "go", "cargo", "git"]) {
      writeFileSync(join(bin, command),
        `#!/bin/bash\nexec "$REAL_NODE" "$RECORDER" ${command} "$@"\n`, { mode: 0o755 });
    }
    const result = spawnSync("/bin/bash", [join(folder, "gate-setup.sh")], {
      env: { HOME: dir, PATH: bin, REAL_NODE: process.execPath, RECORDER: recorder,
        SETUP_LOCKS: JSON.stringify(locks) }, encoding: "utf8", timeout: 5000,
    });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    return result.stdout.trim().split("\n").map(line => JSON.parse(line));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

const setup = readFileSync(join(root, ".github/workflows/gate-setup.sh"), "utf8");
const lockList = spawnSync("git", ["ls-files", "*Cargo.lock"], {
  cwd: root, encoding: "utf8", timeout: 5000,
});
assert.equal(lockList.status, 0, lockList.stderr);
const locks = lockList.stdout.split("\n").filter(Boolean);

function assertFetches(calls, paths) {
  for (const lock of paths) {
    const manifest = lock.replace(/Cargo\.lock$/, "Cargo.toml");
    assert.ok(calls.some(call => call[0] === "cargo" && call[1] === "fetch" &&
      call.includes("--locked") && call[call.indexOf("--manifest-path") + 1] === manifest),
    `setup must fetch ${lock}`);
  }
}

test("Given every Cargo.lock, when setup runs, then each manifest is fetched locked", () => {
  assert.ok(locks.includes("python/pyo3/Cargo.lock"));
  assertFetches(runSetup(setup, locks), locks);
});

test("Given a new nested lockfile, when setup runs, then it is fetched too", () => {
  const paths = [...locks, "nested-package/Cargo.lock"];
  assertFetches(runSetup(setup, paths), paths);
});

const pythonPackages = ["ruff==0.17.6", "pytest==9.2.0", "maturin==1.16.0",
  "setuptools==78.1.1", "wheel==0.46.3", "miss-hit==0.9.44", "fpm==0.14.0"];
function assertPythonSetup(calls) {
  for (const dependency of pythonPackages) {
    assert.ok(calls.some(call => call[0] === "python3" && call.includes("pip") &&
      call.includes("install") && call.includes(dependency)), `setup must install ${dependency}`);
  }
  assert.ok(calls.some(call => call.includes("apt-get") && call.includes("install") &&
    call.includes("python3-venv")), "setup must install python3-venv");
}

test("Given the wheel gate, when setup runs, then Python prerequisites are installed", () => {
  assertPythonSetup(runSetup(setup, locks));
});

for (const dependency of [...pythonPackages, "python3-venv"]) {
  test(`Given ${dependency} removed, when setup is checked, then it names the omission`, () => {
    const changed = setup.replace(dependency, "");
    assert.throws(() => assertPythonSetup(runSetup(changed, locks)),
      error => error.message.includes(`setup must install ${dependency}`));
  });
}

// These commands come with ubuntu-24.04. Setup supplies the other gate tools.
const imageTools = ["bash", "dirname", "find", "sort", "grep", "git", "tar", "mktemp",
  "rm", "mkdir", "cp", "cmp", "basename", "tr", "awk", "diff", "env", "nice",
  "c++", "cc", "g++", "gcc", "nm", "perl", "prove", "podchecker", "python3"];
const aptTools = new Map([
  ["wine", "wine"], ["x86_64-w64-mingw32-gcc", "gcc-mingw-w64-x86-64"], ["gfortran", "gfortran"],
  ["clang-tidy", "clang-tidy"], ["cppcheck", "cppcheck"], ["cobc", "gnucobol"], ["dotnet", "dotnet-sdk-10.0"],
  ["octave", "octave"], ["mkoctfile", "liboctave-dev"],
  ["perlcritic", "libperl-critic-perl"], ["perltidy", "perltidy"],
  ["FFI::Platypus", "libffi-platypus-perl"], ["Test2::V0", "libtest2-suite-perl"],
  ["R", "r-base"], ["testthat", "r-cran-testthat"],
]);
const goTools = new Map([
  ["gofumpt", "mvdan.cc/gofumpt@v0.8.0"],
  ["goimports", "golang.org/x/tools/cmd/goimports@v0.31.0"],
  ["staticcheck", "honnef.co/go/tools/cmd/staticcheck@v0.8.2"],
  ["golangci-lint", "github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0"],
]);
const jsTools = new Map([
  ["eslint", "eslint@9.39.5"], ["prettier", "prettier@3.10.1"],
  ["typescript-eslint", "typescript-eslint@8.74.0"], ["@types/node", "@types/node@22.20.7"],
]);
function assertToolSetup(calls, workflow, gateText = gate) {
  const need = (name, ok) => assert.ok(ok, `setup must provide ${name}`);
  for (const [name, dependency] of aptTools) {
    need(name, calls.some(call => call.includes("apt-get") && call.includes("install") &&
      call.includes(dependency)));
  }
  for (const [name, dependency] of goTools) {
    need(name, calls.some(call => call[0] === "go" && call[1] === "install" &&
      call[2] === dependency));
  }
  need("tsc", calls.some(call => call.includes("npm") && call.includes("install") &&
    call.includes("typescript@5.9.3")));
  for (const [name, dependency] of jsTools) {
    need(name, calls.some(call => call.includes("npm") && call.includes("install") &&
      call.includes("--prefix") && call.includes(dependency)));
  }
  for (const target of targets) {
    need(target, calls.some(call => call[0] === "rustup" && call[1] === "target" &&
      call[2] === "add" && call.includes(target)));
  }
  for (const [name, pattern] of [
    ["cargo", /toolchain: 1\.100\.1/], ["rustup", /uses: dtolnay\/rust-toolchain@/],
    ["rustfmt", /components: clippy, rustfmt/], ["clippy", /components: clippy, rustfmt/],
    ["node", /node-version: 22\.22\.1/], ["go", /go-version: '1\.26\.11'/],
  ]) need(name, pattern.test(workflow));
  const provided = new Set([...imageTools, ...aptTools.keys(), ...goTools.keys(), ...jsTools.keys(),
    "tsc", "cargo", "rustup", "node", "go", "Rscript", "ruff", "maturin", "mh_lint", "fpm"]);
  const required = gateText.match(/for tool in ([^;]+); do/);
  assert.ok(required, "gate must declare its tool prerequisites");
  for (const name of [...required[1].split(/\s+/),
    ...Array.from(gateText.matchAll(/^require_tool ([\w-]+)$/gm), match => match[1])]) {
    need(name, provided.has(name));
  }
}

const setupCalls = runSetup(setup, locks);
for (const workflowName of ["ci.yml"]) {
  const workflow = readFileSync(join(root, ".github/workflows", workflowName), "utf8");
  test(`Given gate prerequisites, when ${workflowName} setup is checked, then each is supplied`, () => {
    assertToolSetup(setupCalls, workflow);
  });
}
const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
for (const [name, dependency] of [...aptTools, ...goTools, ...jsTools, ["tsc", "typescript@5.9.3"]]) {
  test(`Given ${name} removed from setup, when prerequisites are checked, then ${name} is named`, () => {
    const changed = setupCalls.map(call => call.filter(arg => arg !== dependency));
    assert.throws(() => assertToolSetup(changed, ci),
      error => error.message.includes(`setup must provide ${name}`));
  });
}
test("Given apt packages, when setup runs, then apt installs no recommended packages", () => {
  assert.ok(setupCalls.some(call => call.includes("apt-get") && call.includes("install") &&
    call.includes("--no-install-recommends")), "setup must install apt packages without recommends");
});
test("Given a new gate tool, when prerequisites are checked, then missing setup is reported", () => {
  assert.throws(() => assertToolSetup(setupCalls, ci,
    gate.replace("for tool in ", "for tool in new-gate-tool ")),
  /setup must provide new-gate-tool/);
});

function checkMavenWorkflow(workflow) {
  assert.match(workflow, /^on:\n  push:\n    tags: \['v\*'\]\n  workflow_dispatch:/m);
  assert.doesNotMatch(workflow, /uses:\s*ricemath\//);
  for (const action of workflow.split('\n').filter(line => /\buses:/.test(line))) {
    assert.match(action, /uses: [\w./-]+@[a-f0-9]{40} # \S+/);
    assert.doesNotMatch(action, /\.github\/workflows\//);
  }
  const publish = workflow.split(/^  publish:\n/m)[1];
  assert.ok(publish, 'publish job is required');
  assert.match(publish, /^    needs: replay$/m);
  assert.match(publish, /^    if: github\.event_name == 'push' && startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^    environment: maven-central$/m);
  assert.match(publish, /repo\.maven\.apache\.org\/maven2\/com\/ricemath/);
  assert.match(publish, /if error\.code != 404:[\s\S]*raise/);
  assert.match(publish, /ERROR: maven-central publishing secret for \$name is not set/);
  assert.match(publish, /if: steps\.exists\.outputs\.found == 'false'[\s\S]*-Pcentral deploy/);
  assert.doesNotMatch(workflow.split(/^  publish:\n/m)[0], /-Pcentral|\bdeploy\b|secrets\./);
  assert.match(workflow, /unset RICEMATH_PLATES_SHELLS_LIB LD_LIBRARY_PATH DYLD_LIBRARY_PATH/);
  assert.match(workflow, /-Djava\.library\.path= -cp "\$jar\$\{separator\}target\/java\/test-classes" com\.ricemath\.platesshells\.BindingTest/);
  const cWorkflow = readFileSync(join(root, '.github/workflows/c-release.yml'), 'utf8');
  const platforms = text => Array.from(text.matchAll(/- target: (\S+)\n\s+os: (\S+)/g), match => `${match[1]} ${match[2]}`);
  // Level builds repeat a runner, and Windows on ARM64 has no Java replay runner: both stay out.
  const expected = Array.from(new Set(platforms(cWorkflow))).filter(entry => !entry.startsWith('aarch64-pc-windows-msvc '));
  const actual = platforms(workflow);
  assert.deepEqual(actual.slice(0, expected.length), expected, 'native runners must equal C runners');
  assert.deepEqual(actual.slice(expected.length), expected, 'jar replay must run on every C runner');
}

const mavenWorkflow = readFileSync(join(root, '.github/workflows/maven.yml'), 'utf8');
test('Given maven.yml, when checked, then only v tags publish with pinned actions and five native replay runners', () => {
  checkMavenWorkflow(mavenWorkflow);
});
for (const [name, change] of [
  ['manual publishing', text => text.replace("github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')", "github.event_name == 'workflow_dispatch'")],
  ['unpinned action', text => text.replace(/checkout@[a-f0-9]{40}/, 'checkout@main')],
  ['foreign workflow', text => text.replace('actions/checkout@', 'other/project/.github/workflows/build.yml@')],
  ['wrong runner', text => text.replace('os: macos-15-intel', 'os: ubuntu-24.04')],
]) {
  test(`Maven workflow rejects ${name}`, () => assert.throws(() => checkMavenWorkflow(change(mavenWorkflow))));
}

test('Given pom.xml, when metadata is checked, then required fields and the Cargo version pass', () => {
  const result = spawnSync('python3', ['-I', 'java/check_pom.py'], { cwd: root, encoding: 'utf8', timeout: 5000 });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /Maven metadata: com\.ricemath:ricemath-plates-shells:.*: pass/);
});
for (const [name, change] of [
  ['version mismatch', text => text.replace(/<version>[^<]+<\/version>/, '<version>0.0.0</version>')],
  ['missing description', text => text.replace(/<description>.*<\/description>/, '')],
  ['missing license', text => text.replace(/<license><name>MIT License.*?<\/license>/, '')],
  ['dependency', text => text.replace('</project>', '<dependencies><dependency/></dependencies></project>')],
  ['malformed XML', text => text.replace('</project>', '')],
]) {
  test(`Maven metadata rejects ${name}`, () => {
    const dir = mkdtempSync(join(tmpdir(), 'plates-pom-'));
    try {
      const pom = join(dir, 'pom.xml');
      writeFileSync(pom, change(readFileSync(join(root, 'java/pom.xml'), 'utf8')));
      const result = spawnSync('python3', ['-I', 'java/check_pom.py', pom], { cwd: root, encoding: 'utf8', timeout: 5000 });
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.match(result.stderr, /ERROR:/);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
}

const releaseCi = readFileSync(join(root, ".github/workflows/release-ci.yml"), "utf8");
const releaseJobs = Object.fromEntries(["native", "musl", "emulated"].map(name => {
  const start = releaseCi.indexOf(`\n  ${name}:\n`);
  assert.ok(start >= 0, `release-ci.yml has no job ${name}`);
  const next = releaseCi.slice(start + 1).search(/\n  [a-z]+:\n/);
  return [name, next < 0 ? releaseCi.slice(start) : releaseCi.slice(start, start + 1 + next)];
}));
for (const [name, job] of Object.entries(releaseJobs)) {
  test(`Given release-ci.yml, when the ${name} job is read, then it tests the unpacked package`, () => {
    assert.match(job, /cargo package --no-verify --allow-dirty --locked/);
    assert.match(job, /tar -xzf "(\$\{crates\[0\]\}|\$1)" -C /);
    assert.match(job, /(cargo|cross) test --release/);
  });
}
for (const name of ["native", "musl"]) {
  test(`Given release-ci.yml, when the ${name} job is read, then it checks for exactly one .crate file`, () => {
    assert.match(releaseJobs[name], /(\$\{#crates\[@\]\}|\$#)" -ne 1/);
    assert.match(releaseJobs[name], /expected exactly one \.crate file/);
  });
}
test("Given release-ci.yml, when the Windows path is read, then it goes through cygpath", () => {
  assert.match(releaseJobs.native, /RUNNER_OS" = Windows \]; then pkg_dir="\$\(cygpath -u "\$pkg_dir"\)"/);
});
