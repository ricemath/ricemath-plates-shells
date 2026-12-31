import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");
const tools = ["basename", "cmp", "head", "tail", "chmod", "rustc", "ld", "as", "ar", "bash", "env", "cat", "mkdir", "cp", "find", "sort", "grep", "sed", "awk", "tr", "cut", "diff", "tar", "mktemp", "git", "make", "nice", "uname", "readlink", "tee", "touch", "gprbuild", "gnatformat", "gnatcheck", "gnatprove", "maturin", "pyright", "javac", "java", "javadoc", "jar", "eslint", "prettier", "kotlinc", "php", "swift", "pkg-config", "gofmt", "podchecker", "mh_style", "c++", "cargo", "cc", "dotnet", "cobc", "clang-tidy", "cppcheck", "fpm", "g++", "gcc", "gfortran", "go",
  "gofumpt", "goimports", "golangci-lint", "nm", "node", "octave", "mkoctfile", "mh_lint", "perl", "perlcritic",
  "perltidy", "prove", "python3", "R", "Rscript", "ruff", "rustup", "staticcheck", "tsc", "qemu-aarch64", "aarch64-linux-gnu-gcc", "wine", "x86_64-w64-mingw32-gcc"];
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown", "aarch64-unknown-linux-gnu", "x86_64-pc-windows-gnu"];

function runGate({ missing, target, rustupFails, module, component, workflow, jsModule } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "plates-gate-"));
  try {
    const bin = join(dir, "bin");
    mkdirSync(bin);
    mkdirSync(join(dir, "tools"));
    for (const module of ["@types/node", "typescript-eslint"]) {
      if (module !== jsModule) {
        mkdirSync(join(dir, ".local/share/ricemath-js-tools/node_modules", module), { recursive: true });
      }
    }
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
      php: `[ "$MISSING_MODULE" != ffi ]`,
      python3: `case "$*" in *"import $MISSING_MODULE") [ -z "$MISSING_MODULE" ] ;; *) exit 0 ;; esac`,
      Rscript: `case "$*" in *"library($MISSING_MODULE)") [ -z "$MISSING_MODULE" ] ;; *) exit 0 ;; esac`,
      node: `if [ "$1" = --test ]; then exit 0; fi\nexec "$REAL_NODE" "$@"`,
    };
    for (const tool of tools) {
      if (!(Array.isArray(missing) ? missing : [missing]).includes(tool)) {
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
  assert.ok(result.stderr.includes(message.startsWith("MISSING TOOL:") ? message : `gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} stops before cargo`, () => {
    assertFailure(runGate({ missing: tool }), `MISSING TOOL: ${tool}`);
  });
}
for (const target of targets) {
  test(`missing Rust target ${target}`, () => {
    assertFailure(runGate({ target }),
      `MISSING TOOL: Rust target ${target}`);
  });
}
test("rustup failure is reported", () => {
  assertFailure(runGate({ rustupFails: true }), "MISSING TOOL: Rust targets (rustup target list --installed failed)");
});
for (const module of ["FFI::Platypus", "Test2::V0", "pytest", "setuptools", "wheel", "pip", "venv", "testthat", "codetools"]) {
  test(`missing module ${module}`, () => {
    assertFailure(runGate({ module }),
      `MISSING TOOL: ${["testthat", "codetools"].includes(module) ? "R package" : ["FFI::Platypus", "Test2::V0"].includes(module) ? "Perl module" : "Python module"} ${module}`);
  });
}
for (const [component, name] of [["fmt", "rustfmt"], ["clippy", "clippy"]]) {
  test(`missing Rust component ${name}`, () => {
    assertFailure(runGate({ component }), `MISSING TOOL: Rust component ${name}`);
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


for (const [name, from, to] of [
  ["Ada build", 'step "Ada: build, warnings are errors"', 'step "Ada: gnatformat --check"'],
  ["Ada AUnit tests", 'step "Ada: AUnit tests', 'step "Ada: the build left no file'],
]) {
  test(`Given no gprbuild on PATH, when the ${name} step runs, then the gate fails and names gprbuild`, () => {
    const start = gate.indexOf(from);
    const end = gate.indexOf(to, start + 1);
    assert.ok(start >= 0 && end > start, `gate must contain the ${name} step`);
    const dir = mkdtempSync(join(tmpdir(), "plates-ada-"));
    try {
      const bin = join(dir, "bin");
      mkdirSync(bin);
      const stepFn = gate.match(/^step\(\) .*$/m)[0];
      const failFn = gate.match(/^fail\(\) .*$/m)[0];
      const requireFn = gate.match(/^require_tool\(\) \{[\s\S]*?^\}/m)[0];
      writeFileSync(join(dir, "ada.sh"), [
        "set -euo pipefail", stepFn, failFn, requireFn,
        `ada_obj=${JSON.stringify(join(dir, "target/ada"))}`,
        gate.slice(start, end),
      ].join("\n"));
      const result = spawnSync("/bin/bash", [join(dir, "ada.sh")], {
        cwd: dir, env: { HOME: dir, PATH: bin }, encoding: "utf8", timeout: 5000,
      });
      assert.ifError(result.error);
      assert.notEqual(result.status, 0, result.stdout + result.stderr);
      assert.match(result.stderr, /MISSING TOOL: gprbuild/);
      assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED/);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
}

test("Given several missing programs, when preflight runs, then it names all of them", () => {
  const result = runGate({ missing: ["cargo", "node", "gnatformat", "maturin"] });
  for (const tool of ["cargo", "node", "gnatformat", "maturin"]) {
    assertFailure(result, `MISSING TOOL: ${tool}`);
  }
});

test("Given gate scripts, when searched, then no missing-tool skip remains", () => {
  for (const file of ["tools/gate.sh", "kotlin/gate.sh", "php/gate.sh", "swift/gate.sh", "vb/gate.sh"]) {
    assert.doesNotMatch(readFileSync(join(root, file), "utf8"), /SKIPPED/);
  }
  assert.equal((gate.match(/rustup target list --installed/g) ?? []).length, 2);
});

for (const jsModule of ["@types/node", "typescript-eslint"]) {
  test(`Given missing ${jsModule}, when preflight runs, then it fails by name`, () => {
    assertFailure(runGate({ jsModule }), `MISSING TOOL: ${jsModule}`);
  });
}
test("Given missing PHP ffi, when preflight runs, then it fails by name", () => {
  assertFailure(runGate({ module: "ffi" }), "MISSING TOOL: PHP extension ffi");
});
test("Given maturin as a program only, when preflight runs, then it proceeds", () => {
  const result = runGate({ module: "maturin" });
  assert.ifError(result.error);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.doesNotMatch(result.stderr, /MISSING TOOL/);
  const sdist = readFileSync(join(root, "tools/python/sdist_install_check.sh"), "utf8");
  assert.match(sdist, /if .*import maturin[\s\S]*else[\s\S]*maturin build/);
});

for (const [file, tool] of [
  ["kotlin/gate.sh", "kotlinc"], ["php/gate.sh", "php"],
  ["swift/gate.sh", "swift"], ["vb/gate.sh", "dotnet"], ["csharp/pack.sh", "dotnet"],
]) {
  test(`Given no ${tool}, when ${file} runs alone, then it fails by name`, () => {
    const dir = mkdtempSync(join(tmpdir(), "plates-language-prerequisite-"));
    try {
      symlinkSync("/bin/dirname", join(dir, "dirname"));
      const result = spawnSync("/bin/bash", [join(root, file)], {
        cwd: root, env: { HOME: dir, PATH: dir }, encoding: "utf8", timeout: 5000,
      });
      assertFailure(result, `MISSING TOOL: ${tool}`);
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
}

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
  assert.ok(workflow.includes("ghcr.io/ricemath/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed"));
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
  assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write\n      attestations: write\n    steps:/m);
  assert.match(publish, /id: exists[\s\S]*index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}[\s\S]*found=true[\s\S]*found=false/);
  assert.match(workflow, /LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-plates-shells/);
  assert.match(publish, /- run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
  const ci = readFileSync(join(root, ".github/workflows/ci.yml"), "utf8");
  const actions = workflow.split("\n").filter(line => /\buses:/.test(line));
  assert.equal(actions.length, 8);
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
    // The script passes "./Cargo.toml" for a lockfile at the repository root.
    assert.ok(calls.some(call => call[0] === "cargo" && call[1] === "fetch" &&
      call.includes("--locked") && [manifest, `./${manifest}`].includes(call[call.indexOf("--manifest-path") + 1])),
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

// The gate image supplies every tool. Setup only fetches the crates of each locked manifest.
test("Given gate-setup.sh, when it is read, then it installs no tool", () => {
  assert.doesNotMatch(setup, /\b(apt-get|apt|sudo|rustup|npm|pip|pip3|install)\b/);
});

test("Given gate-setup.sh, when setup runs, then only locked cargo fetch commands run", () => {
  const calls = runSetup(setup, locks);
  assert.ok(calls.length > 0, "setup must fetch at least one manifest");
  for (const call of calls) {
    assert.equal(call[0], "cargo", JSON.stringify(call));
    assert.equal(call[1], "fetch", JSON.stringify(call));
    assert.ok(call.includes("--locked"), JSON.stringify(call));
  }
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
