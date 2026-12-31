"""Prove sign and gain sensitivity for the original nineteen mechanics operations.

Mutate only a disposable copy under target, never the working source. Each mutation
reverses the returned components or changes their unit gain to two, leaving input
validation intact. This is a bounded sensitivity check, not an exhaustive mutation
score. The existing independent fresh-point tests must pass before mutation and
fail in both precisions for every mutant. Generate the report with --write.
"""

from __future__ import annotations

import argparse
import os
import pathlib
import re
import shutil
import subprocess
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[2]


def run_tests(work: pathlib.Path) -> subprocess.CompletedProcess[str]:
    """Run only the two independent fresh-point tests, with a bounded build time."""
    return subprocess.run(
        [
            "/usr/bin/nice",
            "-n",
            "10",
            "cargo",
            "test",
            "--offline",
            "--locked",
            "-j",
            "2",
            "--test",
            "sverif",
            "fresh_points_f",
            "--",
            "--test-threads=1",
        ],
        cwd=work,
        env={
            **os.environ,
            "CARGO_TARGET_DIR": str(work / "target"),
            "PATH": str(pathlib.Path(shutil.which("rustup") or "rustup").parent)
            + os.pathsep
            + os.environ.get("PATH", ""),
        },
        capture_output=True,
        text=True,
        check=False,
        timeout=120,
    )


def body_end(source: str, start: int) -> int:
    """Find the balanced closing brace in these brace-balanced function bodies."""
    depth = 1
    for index in range(start + 1, len(source)):
        if source[index] == "{":
            depth += 1
        elif source[index] == "}":
            depth -= 1
            if depth == 0:
                return index
    msg = "unbalanced function body"
    raise ValueError(msg)


def operations() -> dict[str, pathlib.Path]:
    """Read the scope from the existing fresh-point dispatch, not a new inventory."""
    dispatch = (ROOT / "tests/sverif.rs").read_text().split("fn fresh<", 1)[0]
    names = set(re.findall(r'"([a-z_]+)" =>', dispatch)) - {"plate"}
    paths = {}
    for path in (ROOT / "src").glob("*.rs"):
        text = path.read_text()
        for name in names:
            if re.search(r"^pub fn " + name + r"<", text, re.MULTILINE):
                paths[name] = path.relative_to(ROOT)
    if len(paths) != 19 or paths.keys() != names:
        msg = "expected exactly the original nineteen operations"
        raise ValueError(msg)
    return paths


def sweep(work: pathlib.Path) -> list[str]:
    """Require a green baseline and two failing precision tests for each mutation."""
    baseline = run_tests(work)
    if baseline.returncode or "2 passed; 0 failed" not in baseline.stdout:
        msg = "unmutated baseline failed: " + baseline.stdout + baseline.stderr
        raise RuntimeError(msg)
    rows = []
    for name, relative in sorted(operations().items()):
        path = work / relative
        original = path.read_text()
        match = re.search(r"^pub fn " + name + "<", original, re.MULTILINE)
        if match is None:
            msg = "missing function declaration: " + name
            raise ValueError(msg)
        head = match.start()
        start = original.index("{", head)
        end = body_end(original, start)
        for label, expression in [
            ("sign", "-component"),
            ("gain", "component * T::TWO"),
        ]:
            body = (
                "{ (|| {"
                + original[start + 1 : end]
                + "})().map(|value| value.map(|component| "
                + expression
                + ")) }"
            )
            path.write_text(original[:start] + body + original[end + 1 :])
            try:
                result = run_tests(work)
            finally:
                path.write_text(original)
            caught = result.returncode == 101 and all(
                "test " + test + " ... FAILED" in result.stdout
                for test in ["fresh_points_f32", "fresh_points_f64"]
            )
            if not caught:
                msg = (
                    name
                    + " "
                    + label
                    + " was not caught: "
                    + result.stdout
                    + result.stderr
                )
                raise RuntimeError(msg)
            print(name + " " + label + ": caught by f32 and f64", flush=True)
            rows.append(
                "| `" + name + "` | " + label + " | both fresh-point tests fail |"
            )
    return rows


def main() -> None:
    """Run the bounded sweep and optionally write its reproducible evidence report."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    (ROOT / "target").mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(
        prefix="sverif-scope-", dir=ROOT / "target"
    ) as folder:
        work = pathlib.Path(folder)
        for name in ["src", "tests", "vendor", "capi", "wasm", ".cargo"]:
            shutil.copytree(ROOT / name, work / name)
        for name in ["Cargo.toml", "Cargo.lock"]:
            shutil.copy2(ROOT / name, work / name)
        rows = sweep(work)
    report = (
        """# Scope sign and gain sensitivity

Generated by `python3 -I tools/sverif/mutation_scope.py --write`.

The unmutated baseline passes both independent fresh-point precision tests.
Each isolated mutant reverses all returned components or changes unit output
gain to two, inside exactly one of the original nineteen public functions.
Input validation is preserved. Every mutant compiles and both precision tests
fail: 38 caught, zero missed, zero timeouts. No working source is changed.
This bounded check proves output sign and gain sensitivity; it does not claim
exhaustive internal arithmetic mutation coverage or a new verification grade.

| Function | Mutation | Evidence |
|---|---|---|
"""
        + "\n".join(rows)
        + "\n"
    )
    if args.write:
        (ROOT / "docs/mutants/sverif-scope.md").write_text(report)
    print("Scope mutation proof: 38 caught, 0 missed, 0 timeouts")


if __name__ == "__main__":
    main()
