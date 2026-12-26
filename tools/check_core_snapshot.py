#!/usr/bin/env python3
"""Check the vendored ricemath-core copy against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT is checked. A missing, extra, changed or linked
file fails, and the message names the file.
"""
import hashlib
import os
import shutil
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def check(folder):
    """Return a list of problem texts for the folder."""
    problems = []
    listed = {}
    try:
        with open(os.path.join(folder, "SNAPSHOT"), encoding="utf-8") as handle:
            lines = handle.read().splitlines()
    except OSError as error:
        return [f"SNAPSHOT: cannot read: {error}"]
    for line in lines:
        parts = line.split(" ")
        if parts[0] == "file":
            if len(parts) != 3:
                problems.append(f"SNAPSHOT: bad line: {line}")
            else:
                listed[parts[2]] = parts[1]
    if not listed:
        problems.append("SNAPSHOT: no file line")
    for rel, digest in sorted(listed.items()):
        path = os.path.join(folder, rel)
        if os.path.islink(path):
            problems.append(f"{rel}: is a link")
        elif not os.path.isfile(path):
            problems.append(f"{rel}: missing")
        else:
            with open(path, "rb") as handle:
                if hashlib.sha256(handle.read()).hexdigest() != digest:
                    problems.append(f"{rel}: changed")
    for base, dirs, files in os.walk(folder):
        for name in dirs + files:
            path = os.path.join(base, name)
            rel = os.path.relpath(path, folder)
            if os.path.islink(path):
                if rel not in listed:
                    problems.append(f"{rel}: extra link")
            elif os.path.isfile(path) and rel != "SNAPSHOT" and rel not in listed:
                problems.append(f"{rel}: extra")
    return problems


def self_test():
    """Check that a changed, missing, extra and linked file each fail and name the file."""
    scratch = os.path.join(ROOT, "target", "core-snapshot-selftest")
    if os.path.isdir(scratch):
        shutil.rmtree(scratch)
    ok = True
    for case in ("same", "changed", "missing", "extra", "link"):
        copy = os.path.join(scratch, case)
        shutil.copytree(DEFAULT, copy)
        target = os.path.join(copy, "src", "rules.rs")
        if case == "changed":
            with open(target, "ab") as handle:
                handle.write(b" ")
        elif case == "missing":
            os.unlink(target)
        elif case == "extra":
            with open(os.path.join(copy, "extra.txt"), "w", encoding="utf-8") as handle:
                handle.write("x")
        elif case == "link":
            os.unlink(target)
            os.symlink(os.path.join(copy, "src", "lib.rs"), target)
        problems = check(copy)
        name = "extra.txt" if case == "extra" else os.path.join("src", "rules.rs")
        good = (not problems) if case == "same" else any(p.startswith(name) for p in problems)
        print(f"self-test {case}: {'ok' if good else 'FAILED'}")
        ok = ok and good
    shutil.rmtree(scratch)
    return 0 if ok else 1


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for problem in problems:
        print(f"check_core_snapshot: {problem}", file=sys.stderr)
    if not problems:
        print("check_core_snapshot: ok")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
