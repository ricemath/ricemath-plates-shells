"""Check the action pins of the workflow files (standard library only, offline).

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit aef6c9b6 (it does not
exist in that repository), and when a `uses: owner/repo@<ref>` line has a ref that is not
40 lowercase hexadecimal characters. Reports each problem with its file and line.
Usage: check_action_pins.py [--self-test]
"""

import pathlib
import re
import sys

FOLDER = pathlib.Path(".github/workflows")
BAD_PYPI_PIN = "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s*)?uses\s*:\s*(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name: str, text: str) -> list[str]:
    """Return a list of problems 'name:line: message' for one workflow text."""
    problems = []
    for number, line in enumerate(text.splitlines(), start=1):
        match = USES.match(line)
        if match is None:
            continue
        action = match.group(1).strip("'\"")
        if action.startswith("./") or "@" not in action:
            continue
        repo, ref = action.split("@", 1)
        if repo == "pypa/gh-action-pypi-publish" and ref == BAD_PYPI_PIN:
            problems.append(f"{name}:{number}: pypa/gh-action-pypi-publish pinned to "
                            f"{BAD_PYPI_PIN}, which does not exist (use 7245906f...)")
        elif not FULL_SHA.match(ref):
            problems.append(f"{name}:{number}: {repo} ref '{ref}' is not a 40-character "
                            "lowercase hexadecimal commit")
    return problems


def self_test() -> int:
    """Run the built-in cases: the bad pin, a short sha, and a correct file."""
    bad_pin = ("jobs:\n  p:\n    steps:\n"
               f"      - uses: pypa/gh-action-pypi-publish@{BAD_PYPI_PIN} # v1.14.3\n")
    short_sha = ("jobs:\n  b:\n    steps:\n"
                 "      - uses: actions/checkout@3d3c42e5 # v7\n")
    good = ("jobs:\n  p:\n    steps:\n"
            "      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
            " # v1.14.3\n"
            "      - uses: ./local-action\n")
    failures = []
    if len(check_text("bad.yml", bad_pin)) != 1:
        failures.append("the bad pin was not reported once")
    if len(check_text("short.yml", short_sha)) != 1:
        failures.append("the short sha was not reported once")
    if check_text("good.yml", good):
        failures.append("the correct file was reported")
    for failure in failures:
        print(f"check_action_pins: self-test: {failure}", file=sys.stderr)
    return 1 if failures else 0


def main() -> int:
    """Check every workflow file; return the exit status."""
    if "--self-test" in sys.argv[1:]:
        status = self_test()
        if status == 0:
            print("check_action_pins: self-test ok")
        return status
    problems = []
    for path in sorted(FOLDER.glob("*.yml")):
        problems += check_text(path.as_posix(), path.read_text(encoding="utf-8"))
    for problem in problems:
        print(f"gate: ERROR: action pin: {problem}", file=sys.stderr)
    if problems:
        return 1
    print("action pins: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
