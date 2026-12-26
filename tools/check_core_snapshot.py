"""Check the vendored ricemath-core copy against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT is checked. A missing, extra, changed or linked
file fails, and the message names the file.
"""

import hashlib
import pathlib
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def _listed(folder: pathlib.Path, problems: list[str]) -> dict[str, str]:
    """Read the `file <sha256> <path>` lines of SNAPSHOT."""
    listed: dict[str, str] = {}
    try:
        lines = (folder / "SNAPSHOT").read_text(encoding="utf-8").splitlines()
    except OSError as error:
        problems.append(f"SNAPSHOT: cannot read: {error}")
        return listed
    for line in lines:
        parts = line.split(" ")
        if parts[0] != "file":
            continue
        if len(parts) == 3:
            listed[parts[2]] = parts[1]
        else:
            problems.append(f"SNAPSHOT: bad line: {line}")
    if not listed:
        problems.append("SNAPSHOT: no file line")
    return listed


def check(folder: pathlib.Path) -> list[str]:
    """Return a list of problem texts for the folder."""
    problems: list[str] = []
    listed = _listed(folder, problems)
    for rel, digest in sorted(listed.items()):
        path = folder / rel
        if path.is_symlink():
            problems.append(f"{rel}: is a link")
        elif not path.is_file():
            problems.append(f"{rel}: missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            problems.append(f"{rel}: changed")
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if rel == "SNAPSHOT" or rel in listed:
            continue
        if path.is_symlink():
            problems.append(f"{rel}: extra link")
        elif path.is_file():
            problems.append(f"{rel}: extra")
    return problems


def _damage(case: str, copy: pathlib.Path) -> None:
    """Change the copy in the way of the case."""
    target = copy / "src" / "rules.rs"
    if case == "changed":
        target.write_bytes(target.read_bytes() + b" ")
    elif case == "missing":
        target.unlink()
    elif case == "extra":
        (copy / "extra.txt").write_text("x", encoding="utf-8")
    elif case == "link":
        target.unlink()
        target.symlink_to(copy / "src" / "lib.rs")


def self_test() -> int:
    """Check that a changed, missing, extra and linked file each fail and name the file."""
    scratch = ROOT / "target" / "core-snapshot-selftest"
    if scratch.is_dir():
        shutil.rmtree(scratch)
    ok = True
    for case in ("same", "changed", "missing", "extra", "link"):
        copy = scratch / case
        shutil.copytree(DEFAULT, copy)
        _damage(case, copy)
        problems = check(copy)
        name = "extra.txt" if case == "extra" else "src/rules.rs"
        good = (not problems) if case == "same" else any(p.startswith(name) for p in problems)
        print(f"self-test {case}: {'ok' if good else 'FAILED'}")
        ok = ok and good
    shutil.rmtree(scratch)
    return 0 if ok else 1


def main(argv: list[str]) -> int:
    """Run the check on the folder, or the self-test."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = pathlib.Path(argv[1]) if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}", file=sys.stderr)
    if not problems:
        print("check_core_snapshot: ok")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
