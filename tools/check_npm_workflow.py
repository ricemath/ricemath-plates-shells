#!/usr/bin/env python3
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
import re
import sys

PIN = re.compile(r"^[0-9a-f]{40}$")
JOB = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
STEP = re.compile(r"^      - ")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
TAG_CONDITION = "github.ref_type == 'tag'"
DISPATCH = "workflow_dispatch"
DRY_RUN = "--dry-run"
PKG_VERSION = "require('./wasm/js/package.json').version"
TAG_EQUALS = "npm-v${v}"


def jobs_of(lines):
    """Return (name, header_index, end_index) for each job under the jobs: key."""
    if "jobs:" not in lines:
        return []
    start = lines.index("jobs:") + 1
    headers = []
    for i in range(start, len(lines)):
        match = JOB.match(lines[i])
        if match:
            headers.append((match.group(1), i))
    jobs = []
    for k, (name, index) in enumerate(headers):
        end = headers[k + 1][1] if k + 1 < len(headers) else len(lines)
        jobs.append((name, index, end))
    return jobs


def check_text(text):
    """Return a sorted list of (line_number, message) problems for a workflow text."""
    lines = text.splitlines()
    problems = []

    def add(line_number, message):
        problems.append((line_number, message))

    tag_lines = [i for i, line in enumerate(lines) if re.match(r"^\s*tags:", line)]
    tags = re.findall(r"['\"]([^'\"]+)['\"]", lines[tag_lines[0]]) if tag_lines else []
    if tags != ["npm-v*"]:
        add(tag_lines[0] + 1 if tag_lines else 1,
            "tag pattern is not npm-v* (the push tags must be exactly npm-v*)")

    dispatch_dry_run = False
    for _name, start, end in jobs_of(lines):
        job_if = ""
        env_is_npm = False
        pending = []
        step_if = ""
        for i in range(start + 1, end):
            line = lines[i]
            if line.startswith("    if:"):
                job_if = line.split(":", 1)[1].strip()
            if line.startswith("    environment:"):
                value = line.split(":", 1)[1].strip()
                next_line = lines[i + 1].strip() if i + 1 < end else ""
                env_is_npm = value == "npm" or (value == "" and next_line == "name: npm")
            if STEP.match(line):
                step_if = ""
            if line.startswith("        if:"):
                step_if = line.split(":", 1)[1].strip()
            stripped = line.strip()
            if stripped.startswith("#"):
                continue
            if "npm publish" in line:
                pending.append((i, step_if))
        for i, step_condition in pending:
            condition = job_if + " " + step_condition
            if DRY_RUN in lines[i]:
                if DISPATCH in condition:
                    dispatch_dry_run = True
                continue
            tag_only = TAG_CONDITION in condition and DISPATCH not in condition
            if not tag_only:
                add(i + 1, "npm publish without --dry-run can run on workflow_dispatch "
                           "(the publish must run only when github.ref_type == 'tag')")
            if not env_is_npm:
                add(i + 1, "the publish has no environment: npm")

    has_version = any(PKG_VERSION in line for line in lines)
    has_compare = any(TAG_EQUALS in line for line in lines)
    if not (has_version and has_compare):
        add(1, "the tag/version check is missing "
               "(compare the tag with npm-v plus the package.json version)")
    if not dispatch_dry_run:
        add(1, "a manual run does not run npm publish --dry-run")

    for i, line in enumerate(lines):
        match = USES.match(line)
        if match:
            value = match.group(1)
            ref = value.rsplit("@", 1)[-1] if "@" in value else ""
            if not PIN.match(ref):
                add(i + 1, f"action is not pinned by a 40-character commit sha: {value}")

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


def self_test():
    """Run each failure case and the good file. Return 0 when all cases behave."""
    cases = [
        ("good file", GOOD, None),
        ("publish can run on workflow_dispatch",
         GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
         "workflow_dispatch"),
        ("publish has no environment: npm",
         GOOD.replace("    environment: npm\n", ""),
         "environment: npm"),
        ("tag pattern is not npm-v*",
         GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"),
         "tag pattern"),
        ("tag/version check is missing",
         GOOD.replace('test "${TAG}" = "npm-v${v}"', "true"),
         "tag/version check"),
        ("action not pinned by sha",
         GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                      "actions/checkout@v4", 1),
         "not pinned"),
    ]
    failures = []
    for name, text, expected in cases:
        problems = check_text(text)
        if expected is None:
            if problems:
                failures.append(f"{name}: unexpected problems {problems}")
            continue
        matching = [p for p in problems if expected in p[1] and p[0] >= 1]
        if not matching:
            failures.append(f"{name}: expected a problem containing {expected!r}, got {problems}")
    if failures:
        for failure in failures:
            print(f"self-test FAILED: {failure}", file=sys.stderr)
        return 1
    print(f"self-test ok: {len(cases)} cases")
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    if len(argv) != 2:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[1]
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    problems = check_text(text)
    for line_number, message in problems:
        print(f"{path}:{line_number}: {message}", file=sys.stderr)
    if problems:
        return 1
    print(f"npm workflow ok: {path}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
