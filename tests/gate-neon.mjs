// ARM64 gate prerequisites fail by name and accept either emulator executable.
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import test from "node:test";

const gate = readFileSync(new URL("../tools/gate.sh", import.meta.url), "utf8");
const helpers = gate.slice(gate.indexOf("fail() {"), gate.indexOf("for tool in c++"));
const start = gate.indexOf("qemu_aarch64=qemu-aarch64\n");
const endMark = "require_target aarch64-unknown-linux-gnu\n";
const checks = gate.slice(start, gate.indexOf(endMark, start) + endMark.length);

function run({ missing = "", emulator = "qemu-aarch64", target = true } = {}) {
  const dir = mkdtempSync(join(tmpdir(), "plates-neon-gate-"));
  try {
    const bin = join(dir, "bin");
    mkdirSync(bin);
    for (const tool of ["aarch64-linux-gnu-gcc", emulator, "rustup"]) {
      if (tool !== missing) {
        const body = tool === "rustup"
          ? `printf '%s\\n' '${target ? "aarch64-unknown-linux-gnu" : ""}'`
          : "exit 0";
        writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
      }
    }
    return spawnSync("/bin/bash", ["-c", `${helpers}\n${checks}\nprintf '%s' "$qemu_aarch64"`], {
      env: { PATH: bin }, encoding: "utf8", timeout: 5000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

for (const missing of ["aarch64-linux-gnu-gcc", "qemu-aarch64"]) {
  test(`missing ${missing} fails by name`, () => {
    const result = run({ missing });
    assert.ifError(result.error);
    assert.equal(result.status, 1);
    assert.match(result.stderr, new RegExp(`required tool ${missing} is not installed`));
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
  });
}

test("missing ARM64 Rust target fails by name", () => {
  const result = run({ target: false });
  assert.ifError(result.error);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /required Rust target aarch64-unknown-linux-gnu is not installed/);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
});

for (const emulator of ["qemu-aarch64", "qemu-aarch64-static"]) {
  test(`${emulator} satisfies the emulator requirement`, () => {
    const result = run({ emulator });
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout, emulator);
  });
}
