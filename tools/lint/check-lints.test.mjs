import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import test from "node:test";

const checker = fileURLToPath(new URL("check_lints.py", import.meta.url));

function check(body) {
  const result = spawnSync("python3", ["-I", "-c", `
import importlib.util
import pathlib
import tempfile
from unittest.mock import patch
import subprocess
spec = importlib.util.spec_from_file_location("lint_checker", ${JSON.stringify(checker)})
checker = importlib.util.module_from_spec(spec)
spec.loader.exec_module(checker)
with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory)
${body.split("\n").map(line => `    ${line}`).join("\n")}
`], { encoding: "utf8", timeout: 5000 });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
}

test("Given conditional expect, when counted, then each lint enters baseline", () => {
  check(`(root / "lib.rs").write_text('#[cfg_attr(test, expect(dead_code, unused_imports, reason = "test helper"))]\\n')
faults, counts = checker.counts(root)
assert faults == [], faults
assert counts == {"lib.rs": 2}, counts`);
});

test("Given conditional expect without reason, when checked, then it fails", () => {
  check(`(root / "lib.rs").write_text("#[cfg_attr(test, expect(dead_code))]\\n")
faults, _ = checker.counts(root)
assert any("without reason" in fault for fault in faults), faults`);
});

test("Given Python noqa comments, when checked, then spacing cannot bypass ban", () => {
  check(`for comment in ("#noqa", "#  noqa: F401", "# NOQA: F401"):
    (root / "sample.py").write_text("import os  " + comment + "\\n")
    faults, _ = checker.counts(root)
    assert any("noqa" in fault for fault in faults), (comment, faults)`);
});

test("Given noqa text in a string, when checked, then no comment is reported", () => {
  check(`(root / "sample.py").write_text('message = "# noqa"\\n')
faults, _ = checker.counts(root)
assert faults == [], faults`);
});

test("Given failed Ruff process, when checked, then empty output cannot pass", () => {
  check(`folder = root / "tools" / "lint"
folder.mkdir(parents=True)
(folder / "ruff-baseline.toml").write_text('extend = "ruff.toml"\\n[lint.extend-per-file-ignores]\\n')
(root / "tools" / "sample.py").write_text("pass\\n")
with patch.object(checker.shutil, "which", return_value="ruff"), patch.object(checker.subprocess, "run", return_value=subprocess.CompletedProcess([], 2, "", "invalid config")):
    faults = checker.check_r5(root)
assert faults, faults`);
});

test("Given Python sources, when Ruff runs, then arguments are fixed and scan exclusions match", () => {
  check(`folder = root / "tools" / "lint"
folder.mkdir(parents=True)
(folder / "ruff-baseline.toml").write_text('extend = "ruff.toml"\\n[lint.extend-per-file-ignores]\\n')
(root / "tools" / "sample.py").write_text("pass\\n")
with patch.object(checker.shutil, "which", return_value="/opt/bin/ruff"), patch.object(checker.subprocess, "run", return_value=subprocess.CompletedProcess([], 0, "[]", "")) as run:
    assert checker.check_r5(root) == []
args, kwargs = run.call_args
assert args[0] == ["/usr/bin/env", "ruff", "check", "--config", "tools/lint/ruff.toml", "--output-format", "json", "--exit-zero", "--no-respect-gitignore", "--config", 'include=["*.py"]', "--exclude", ".git,target,node_modules", "tools", "tests"], args
assert kwargs == dict(cwd=root, capture_output=True, text=True, check=False), kwargs`);
});

test("Given unavailable Ruff, when checked, then it fails without starting a process", () => {
  check(`folder = root / "tools" / "lint"
folder.mkdir(parents=True)
(folder / "ruff-baseline.toml").write_text('extend = "ruff.toml"\\n[lint.extend-per-file-ignores]\\n')
(root / "tools" / "sample.py").write_text("pass\\n")
with patch.object(checker.shutil, "which", return_value=None), patch.object(checker.subprocess, "run") as run:
    assert checker.check_r5(root) == ["MISSING TOOL: ruff"]
    run.assert_not_called()`);
});


test("Given no Ruff executable, when baseline checking runs, then it fails by name", () => {
  check(`folder = root / "tools" / "lint"
folder.mkdir(parents=True)
(folder / "ruff-baseline.toml").write_text('extend = "ruff.toml"\\n[lint.extend-per-file-ignores]\\n')
with patch.object(checker.shutil, "which", return_value=None):
    assert checker.check_r5(root) == ["MISSING TOOL: ruff"]`);
});
