"""Check the npm publish workflow, .github/workflows/npm.yml.

Standard library only. Usage:
  python3 tools/check_npm_workflow.py FILE
  python3 tools/check_npm_workflow.py --self-test

Each failure prints FILE:LINE: message and the exit status is 1.
Rules checked:
  - a publish without --dry-run runs only for a tag (never on workflow_dispatch);
  - the publish job has environment: npm;
  - the push tags are exactly npm-v*;
  - a tag/version check compares the tag with npm-v plus the package.json version;
  - a manual run runs npm publish --dry-run;
  - every action is pinned by a 40-character commit sha.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

PIN = re.compile(r"^[0-9a-f]{40}$")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP = re.compile(r"^      - ")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
TAG_LINE = re.compile(r"^\s*tags:")
TAG_CONDITION = "github.ref_type == 'tag'"
DISPATCH = "workflow_dispatch"
DRY_RUN = "--dry-run"
PKG_VERSION = "require('./wasm/js/package.json').version"
TAG_EQUALS = "npm-v${v}"
PUBLISH_IF = "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"
ENVIRONMENT = "    environment: npm\n"
TAG_PATTERN = "tags: ['npm-v*']"
TAG_TEST = 'test "${TAG}" = "npm-v${v}"'
CHECKOUT = "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2"


def jobs_of(lines: list[str]) -> list[tuple[str, int, int]]:
    """Return the name, header line index and end index of each job."""
    if "jobs:" not in lines:
        return []
    start = lines.index("jobs:") + 1
    headers = [(m.group(1), i) for i, line in enumerate(lines[start:], start)
               if (m := JOB.match(line))]
    ends = [index for _name, index in headers[1:]] + [len(lines)]
    return [(name, index, end) for (name, index), end in zip(headers, ends, strict=True)]


def scan_job(lines: list[str], start: int, end: int) -> tuple[str, bool, list[tuple[int, str]]]:
    """Return the job if condition, whether the job uses environment npm, and its publish lines."""
    job_if = ""
    env_is_npm = False
    step_if = ""
    publishes: list[tuple[int, str]] = []
    for i in range(start + 1, end):
        line = lines[i]
        if line.startswith("    if:"):
            job_if = line.split(":", 1)[1].strip()
        elif line.startswith("    environment:"):
            value = line.split(":", 1)[1].strip()
            following = lines[i + 1].strip() if i + 1 < end else ""
            env_is_npm = value == "npm" or (value == "" and following == "name: npm")
        if STEP.match(line):
            step_if = ""
        elif line.startswith("        if:"):
            step_if = line.split(":", 1)[1].strip()
        if "npm publish" in line and not line.strip().startswith("#"):
            publishes.append((i, step_if))
    return job_if, env_is_npm, publishes


def job_problems(lines: list[str], start: int, end: int) -> tuple[list[tuple[int, str]], bool]:
    """Return the problems of one job and whether it has a manual dry run."""
    job_if, env_is_npm, publishes = scan_job(lines, start, end)
    problems: list[tuple[int, str]] = []
    dispatch_dry_run = False
    for i, step_condition in publishes:
        condition = f"{job_if} {step_condition}"
        if DRY_RUN in lines[i]:
            dispatch_dry_run = dispatch_dry_run or DISPATCH in condition
            continue
        if TAG_CONDITION not in condition or DISPATCH in condition:
            problems.append((i + 1, "npm publish without --dry-run can run on workflow_dispatch "
                                    "(the publish must run only when github.ref_type == 'tag')"))
        if not env_is_npm:
            problems.append((i + 1, "the publish has no environment: npm"))
    return problems, dispatch_dry_run


def tag_problems(lines: list[str]) -> list[tuple[int, str]]:
    """Return a problem when the push tags are not exactly npm-v*."""
    tag_lines = [i for i, line in enumerate(lines) if TAG_LINE.match(line)]
    tags = re.findall(r"['\"]([^'\"]+)['\"]", lines[tag_lines[0]]) if tag_lines else []
    if tags == ["npm-v*"]:
        return []
    line_number = tag_lines[0] + 1 if tag_lines else 1
    return [(line_number, "tag pattern is not npm-v* (the push tags must be exactly npm-v*)")]


def pin_problems(lines: list[str]) -> list[tuple[int, str]]:
    """Return a problem for each action that is not pinned by a 40-character commit sha."""
    uses = [(i + 1, m.group(1)) for i, line in enumerate(lines) if (m := USES.match(line))]
    return [(number, f"action is not pinned by a 40-character commit sha: {value}")
            for number, value in uses if not PIN.match(value.rpartition("@")[2])]


def check_text(text: str) -> list[tuple[int, str]]:
    """Return the sorted (line, message) problems of a workflow text."""
    lines = text.splitlines()
    problems = tag_problems(lines)
    dispatch_dry_run = False
    for _name, start, end in jobs_of(lines):
        found, dry_run = job_problems(lines, start, end)
        problems.extend(found)
        dispatch_dry_run = dispatch_dry_run or dry_run
    has_version = any(PKG_VERSION in line for line in lines)
    has_compare = any(TAG_EQUALS in line for line in lines)
    if not (has_version and has_compare):
        problems.append((1, "the tag/version check is missing "
                            "(compare the tag with npm-v plus the package.json version)"))
    if not dispatch_dry_run:
        problems.append((1, "a manual run does not run npm publish --dry-run"))
    problems.extend(pin_problems(lines))
    return sorted(problems)


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: npm 11.5.1
        run: npm install -g npm@11.5.1
      - name: tag is npm-v plus the package.json version
        if: github.ref_type == 'tag'
        env:
          TAG: ${{ github.ref_name }}
        run: |
          v="$(node -p "require('./wasm/js/package.json').version")"
          test "${TAG}" = "npm-v${v}"
      - name: dry run (manual run only)
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
        working-directory: wasm/js
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: npm 11.5.1
        run: npm install -g npm@11.5.1
      - name: tag is npm-v plus the package.json version
        env:
          TAG: ${{ github.ref_name }}
        run: |
          v="$(node -p "require('./wasm/js/package.json').version")"
          test "${TAG}" = "npm-v${v}"
      - run: npm publish --provenance --access public
        working-directory: wasm/js
"""


def self_test() -> int:
    """Run each failure case and the good file. Return 0 when all cases behave."""
    cases = [
        ("good file", GOOD, None),
        ("publish can run on workflow_dispatch", GOOD.replace(PUBLISH_IF, ""),
         "workflow_dispatch"),
        ("publish has no environment: npm", GOOD.replace(ENVIRONMENT, ""),
         "environment: npm"),
        ("tag pattern is not npm-v*", GOOD.replace(TAG_PATTERN, "tags: ['v*']"),
         "tag pattern"),
        ("tag/version check is missing", GOOD.replace(TAG_TEST, "true"),
         "tag/version check"),
        ("action not pinned by sha", GOOD.replace(CHECKOUT, "actions/checkout@v4", 1),
         "not pinned"),
    ]
    failures: list[str] = []
    for name, text, expected in cases:
        problems = check_text(text)
        if expected is None:
            if problems:
                failures.append(f"{name}: unexpected problems {problems}")
        elif not [p for p in problems if expected in p[1] and p[0] >= 1]:
            failures.append(f"{name}: expected a problem containing {expected!r}, got {problems}")
    for failure in failures:
        print(f"self-test FAILED: {failure}", file=sys.stderr)
    if failures:
        return 1
    print(f"self-test ok: {len(cases)} cases")
    return 0


def main(argv: list[str]) -> int:
    """Check the workflow file named in argv, or run the self-test. Return the exit status."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[1]
    problems = check_text(Path(path).read_text(encoding="utf-8"))
    for line_number, message in problems:
        print(f"{path}:{line_number}: {message}", file=sys.stderr)
    if problems:
        return 1
    print(f"npm workflow ok: {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
