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

TOOLCHAIN_USE = re.compile(
    r"^\s*(?:-\s*)?uses:\s*dtolnay/rust-toolchain@([0-9a-fA-F]{40})(?![0-9a-fA-F])"
)
TOOLCHAIN_INPUT = re.compile(r"^\s*toolchain:\s*\S")
BEFORE_SCRIPT = re.compile(r"^(\s*)before-script-linux:\s*(.*?)\s*$")


def indent_of(line: str) -> int:
    """Return the number of leading spaces of a line."""
    return len(line) - len(line.lstrip(" "))


def check_toolchain_inputs(text: str) -> list[str]:
    """Return a problem for each step that pins dtolnay/rust-toolchain by commit id with no input."""
    lines = text.split("\n")
    problems: list[str] = []
    for index, line in enumerate(lines):
        if not TOOLCHAIN_USE.match(line):
            continue
        dash_column = indent_of(line)
        block = [line]
        for follow in lines[index + 1:]:
            if follow.strip() and indent_of(follow) <= dash_column:
                break
            block.append(follow)
        if not any(TOOLCHAIN_INPUT.match(item) for item in block):
            problems.append(
                f"line {index + 1}: dtolnay/rust-toolchain by commit id has no toolchain input"
            )
    return problems


def before_script_values(text: str) -> list[tuple[int, str]]:
    """Return (line number, value) of each before-script-linux key, folded lines joined."""
    lines = text.split("\n")
    values: list[tuple[int, str]] = []
    for index, line in enumerate(lines):
        match = BEFORE_SCRIPT.match(line)
        if not match:
            continue
        key_indent = len(match.group(1))
        rest = match.group(2)
        if rest[:1] in (">", "|"):
            parts: list[str] = []
            for follow in lines[index + 1:]:
                if follow.strip() and indent_of(follow) <= key_indent:
                    break
                if follow.strip():
                    parts.append(follow.strip())
            values.append((index + 1, " ".join(parts)))
        else:
            values.append((index + 1, rest.strip("'\"")))
    return values


def check_linux_folders(text: str) -> list[str]:
    """Return a problem for each folder made with mkdir that no chmod command names."""
    problems: list[str] = []
    for number, value in before_script_values(text):
        commands = [command.split() for command in re.split(r"&&|;", value)]
        for command in commands:
            if not command or command[0] != "mkdir":
                continue
            for folder in (token for token in command[1:] if not token.startswith("-")):
                chmod_named = any(
                    item and item[0] == "chmod" and folder in item[1:] for item in commands
                )
                if not chmod_named:
                    problems.append(
                        f"line {number}: before-script-linux makes folder {folder} with mkdir "
                        "and has no chmod command for it"
                    )
    return problems


def check_text(text: str) -> list[str]:
    """Return every problem found in one workflow file text."""
    return check_toolchain_inputs(text) + check_linux_folders(text)


SELF_TESTS: list[tuple[str, bool]] = [
    # (sample, True when the check must report a problem)
    (
        "      - uses: dtolnay/rust-toolchain@6d653acede28d24f02e3cd41383119e8b1b35921 # stable\n"
        "        with:\n          toolchain: stable\n"
        "      - name: next\n        run: echo\n",
        False,
    ),
    (
        "      - uses: dtolnay/rust-toolchain@6d653acede28d24f02e3cd41383119e8b1b35921 # stable\n"
        "      - name: next\n        run: echo\n",
        True,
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


def self_test() -> list[str]:
    """Return the failures of the built-in cases; an empty list means all cases behave."""
    failures: list[str] = []
    for index, (sample, must_report) in enumerate(SELF_TESTS):
        found = check_text(sample)
        if bool(found) != must_report:
            failures.append(f"self-test case {index}: expected problem={must_report}, got {found}")
    return failures


def main(argv: list[str]) -> int:
    """Run the self-test when asked, then check every workflow file in the folder."""
    if "--self-test" in argv:
        failures = self_test()
        for failure in failures:
            print(f"gate: ERROR: check_wheels_workflow: {failure}", file=sys.stderr)
        if failures:
            return 1
        print("check_wheels_workflow self-test: ok")
        argv = [arg for arg in argv if arg != "--self-test"]
    folder = pathlib.Path(argv[0] if argv else ".github/workflows")
    problems: list[str] = []
    for path in sorted(folder.glob("*.yml")):
        problems.extend(f"{path}: {problem}" for problem in check_text(path.read_text(encoding="utf-8")))
    for problem in problems:
        print(f"gate: ERROR: {problem}", file=sys.stderr)
    if problems:
        return 1
    print("workflow toolchain inputs and Linux library folders: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
