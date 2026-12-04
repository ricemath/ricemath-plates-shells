import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import test from "node:test";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const gate = readFileSync(join(root, "tools/gate.sh"), "utf8");
const tools = ["c++", "cargo", "cc", "clang-tidy", "cppcheck", "g++", "gcc", "go",
  "gofumpt", "goimports", "golangci-lint", "nm", "node", "perl", "perlcritic",
  "perltidy", "prove", "python3", "ruff", "rustup", "staticcheck", "tsc"];
const targets = ["thumbv7em-none-eabihf", "wasm32-unknown-unknown"];

function runGate({ missing, target, rustupFails, module, component, workflow } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "plates-gate-"));
  try {
    const bin = join(dir, "bin");
    mkdirSync(bin);
    mkdirSync(join(dir, "tools"));
    writeFileSync(join(dir, "tools/gate.sh"), gate);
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
    ['if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"']);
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
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /jobs:\n  gate:\n    runs-on: ubuntu-24\.04/);
  assert.match(workflow, /run: bash \.github\/workflows\/gate-setup\.sh[\s\S]*run: node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]*run: nice -n 10 tools\/gate\.sh/);
  const actions = workflow.split("\n").filter(line => /\buses:/.test(line));
  assert.equal(actions.length, 4);
  for (const action of actions) {
    assert.match(action, /uses: [\w./-]+@[a-f0-9]{40} # \S+/);
  }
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

test("CFF explicitly empty owner fields pass", () => {
  const citation = readFileSync(join(root, "CITATION.cff"), "utf8");
  const result = runReleaseCheck({ "CITATION.cff": citation + '\norcid: ""\ndoi: ""\ndate-released: ""\n' });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
