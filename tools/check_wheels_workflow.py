#!/usr/bin/env python3
"""Gate check for the workflow files: the Rust toolchain input and the Linux library folder.

Two rules, read from .github/workflows/*.yml as text (standard library only):
1. A step that uses dtolnay/rust-toolchain@<40-character commit id> has a toolchain input.
   The action reads the toolchain from a branch name only, so a commit id needs the input.
2. A before-script-linux value that makes a folder with mkdir has a chmod command that names
   the same folder, because the container runs as root and the runner user must write there.

Usage: python3 -I tools/check_wheels_workflow.py [--self-test] [workflow folder]
"""

import pathlib
import re
import sys

TOOLCHAIN_USE = re.compile(r"^\s*(?:-\s*)?uses:\s*dtolnay/rust-toolchain@([0-9a-fA-F]{40})(?![0-9a-fA-F])")
TOOLCHAIN_INPUT = re.compile(r"^\s*toolchain:\s*\S")
BEFORE_SCRIPT = re.compile(r"^(\s*)before-script-linux:\s*(.*?)\s*$")


def indent_of(line):
    return len(line) - len(line.lstrip(" "))


def step_blocks_with_toolchain_use(lines):
    """Yield (line number, block lines) for each step whose uses line pins dtolnay/rust-toolchain."""
    for index, line in enumerate(lines):
        if not TOOLCHAIN_USE.match(line):
            continue
        dash_column = indent_of(line)
        block = [line]
        for follow in lines[index + 1:]:
            if follow.strip() and indent_of(follow) <= dash_column:
                break
            block.append(follow)
        yield index + 1, block


def check_toolchain_inputs(text):
    problems = []
    for number, block in step_blocks_with_toolchain_use(text.split("\n")):
        if not any(TOOLCHAIN_INPUT.match(line) for line in block):
            problems.append(f"line {number}: dtolnay/rust-toolchain@<commit id> step has no toolchain input")
    return problems


def before_script_values(text):
    """Yield (line number, value) of each before-script-linux key, folded lines joined by spaces."""
    lines = text.split("\n")
    for index, line in enumerate(lines):
        match = BEFORE_SCRIPT.match(line)
        if not match:
            continue
        key_indent = len(match.group(1))
        rest = match.group(2)
        if rest[:1] in (">", "|"):
            parts = []
            for follow in lines[index + 1:]:
                if follow.strip() and indent_of(follow) <= key_indent:
                    break
                if follow.strip():
                    parts.append(follow.strip())
            yield index + 1, " ".join(parts)
        else:
            yield index + 1, rest.strip("'\"")


def check_linux_folders(text):
    problems = []
    for number, value in before_script_values(text):
        commands = [c.split() for c in re.split(r"&&|;", value)]
        for command in commands:
            if not command or command[0] != "mkdir":
                continue
            folders = [t for t in command[1:] if not t.startswith("-")]
            for folder in folders:
                chmod_named = any(
                    cmd and cmd[0] == "chmod" and folder in cmd[1:] for cmd in commands
                )
                if not chmod_named:
                    problems.append(
                        f"line {number}: before-script-linux makes folder {folder} with mkdir "
                        "and has no chmod command for it"
                    )
    return problems


def check_text(text):
    return check_toolchain_inputs(text) + check_linux_folders(text)


SELF_TESTS = [
    (
        "uses: dtolnay/rust-toolchain@6d653acede28d24f02e3cd41383119e8b1b35921 # stable\n",
        True,
    ),
    (
        "      - uses: dtolnay/rust-toolchain@6d653acede28d24f02e3cd41383119e8b1b35921 # stable\n"
        "        with:\n          toolchain: stable\n"
        "      - name: next\n        run: echo\n",
        False,
    ),
    (
        "      - uses: dtolnay/rust-toolchain@6d653acede28d24f02e3cd41383119e8b1b35921 # stable\n"
        "      - name: next\n        with:\n          toolchain: stable\n",
        True,
    ),
    (
        "          before-script-linux: >-\n"
        "            cargo build &&\n"
        "            mkdir -p pyrmathplatesshells/_lib &&\n"
        "            cp ../x pyrmathplatesshells/_lib/\n",
        True,
    ),
    (
        "          before-script-linux: >-\n"
        "            cargo build &&\n"
        "            mkdir -p pyrmathplatesshells/_lib &&\n"
        "            cp ../x pyrmathplatesshells/_lib/ &&\n"
        "            chmod a+rwx pyrmathplatesshells/_lib\n",
        False,
    ),
    (
        "          before-script-linux: >-\n"
        "            mkdir -p pyrmathplatesshells/_lib &&\n"
        "            chmod a+rwx other/folder\n",
        True,
    ),
]


def self_test():
    failures = []
    for index, (sample, should_fail) in enumerate(SELF_TESTS):
        found = check_text(sample)
        if bool(found) != should_fail:
            failures.append(f"self-test case {index}: expected problems={should_fail}, got {found}")
    return failures


def main(argv):
    if "--self-test" in argv:
        failures = self_test()
        for failure in failures:
            print(f"gate: ERROR: check_wheels_workflow: {failure}", file=sys.stderr)
        if failures:
            return 1
        print("check_wheels_workflow self-test: ok")
        argv = [a for a in argv if a != "--self-test"]
    folder = pathlib.Path(argv[0] if argv else ".github/workflows")
    problems = []
    for path in sorted(folder.glob("*.yml")):
        for problem in check_text(path.read_text(encoding="utf-8")):
            problems.append(f"{path}: {problem}")
    for problem in problems:
        print(f"gate: ERROR: {problem}", file=sys.stderr)
    if problems:
        return 1
    print("workflow toolchain inputs and Linux library folders: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
