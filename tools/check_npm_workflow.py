#!/usr/bin/env python3
"""Check .github/workflows/npm.yml: the npm publish runs only on a tag, from environment npm.

Rules (each failure prints file:line and the rule):
- the push tag pattern is exactly npm-v*;
- the tag is checked against the version of wasm/js/package.json;
- a manual run (workflow_dispatch) runs npm publish --dry-run --access public;
- a step that runs npm publish without --dry-run sits in a job that runs only on a
  tag npm-v* and that has environment: npm;
- every action is pinned by a 40-character commit sha, with the version in a comment.

Usage: python3 -I tools/check_npm_workflow.py [WORKFLOW]
       python3 -I tools/check_npm_workflow.py --self-test
Standard library only.
"""

import re
import sys

DEFAULT_PATH = ".github/workflows/npm.yml"
TAG_GUARD = "github.ref_type == 'tag'"
TAG_PREFIX_GUARD = "startsWith(github.ref_name, 'npm-v')"
JOB_LINE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
USES_LINE = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
PINNED = re.compile(r"^[^@\s]+@[0-9a-f]{40}\s+# v\S+")


def job_ranges(lines):
    """Return (name, first_index, end_index) for each job under the jobs: key."""
    start = next((i for i, line in enumerate(lines) if line == "jobs:"), None)
    if start is None:
        return []
    starts = [(i, JOB_LINE.match(lines[i]).group(1))
              for i in range(start + 1, len(lines)) if JOB_LINE.match(lines[i])]
    ranges = []
    for position, (index, name) in enumerate(starts):
        end = starts[position + 1][0] if position + 1 < len(starts) else len(lines)
        ranges.append((name, index, end))
    return ranges


def check_text(text):
    """Return a list of (line_number, message); an empty list means the file passes."""
    lines = text.splitlines()
    failures = []
    dispatch = any(line.strip() == "workflow_dispatch:" for line in lines)
    tags = [(i + 1, line) for i, line in enumerate(lines) if re.match(r"^\s*tags:", line)]
    tag_ok = any(re.match(r"^\s*tags:\s*\[\s*['\"]npm-v\*['\"]\s*\]\s*$", line) for _, line in tags)
    if not tag_ok:
        line_no = tags[0][0] if tags else 1
        failures.append((line_no, "the tag pattern must be exactly npm-v* (tags: ['npm-v*'])"))
    if "npm-v${version}" not in text or "wasm/js/package.json" not in text:
        failures.append((1, "the tag/version check is missing (tag must equal npm-v plus the "
                            "version in wasm/js/package.json)"))
    if dispatch and not any("npm publish --dry-run --access public" in line for line in lines):
        failures.append((1, "a workflow_dispatch run must run npm publish --dry-run --access public"))
    for name, first, end in job_ranges(lines):
        job_if = next((lines[i] for i in range(first + 1, end) if re.match(r"^    if:", lines[i])), "")
        has_env = any(re.match(r"^    environment:\s*npm\s*$", lines[i]) for i in range(first + 1, end))
        for i in range(first, end):
            line = lines[i]
            if "npm publish" not in line or "--dry-run" in line:
                continue
            if TAG_GUARD not in job_if or TAG_PREFIX_GUARD not in job_if:
                failures.append((i + 1, f"job {name}: npm publish without --dry-run can run on "
                                        "workflow_dispatch (the job needs an if: on a tag npm-v*)"))
            if not has_env:
                failures.append((i + 1, f"job {name}: the publish has no environment: npm"))
    for number, line in enumerate(lines, start=1):
        if USES_LINE.match(line):
            rest = line.split("uses:", 1)[1].strip()
            if not PINNED.match(rest):
                failures.append((number, f"action is not pinned by a 40-character sha: {rest}"))
    return failures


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
      - name: Check the tag
        if: github.ref_type == 'tag'
        run: |
          version="$(node -p "require('./wasm/js/package.json').version")"
          test "$GITHUB_REF_NAME" = "npm-v${version}"
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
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
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def self_test():
    cases = {
        "dispatch publish": (
            GOOD.replace("    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
            "can run on workflow_dispatch"),
        "no environment": (
            GOOD.replace("    environment: npm\n", ""), "no environment: npm"),
        "tag pattern": (
            GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "npm-v*"),
        "no version check": (
            GOOD.replace('test "$GITHUB_REF_NAME" = "npm-v${version}"', "true"), "tag/version check"),
        "dispatch without dry run": (
            GOOD.replace("npm publish --dry-run --access public", "echo skipped"), "--dry-run"),
        "unpinned action": (
            GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                         "actions/checkout@v4", 1), "pinned"),
    }
    failed = []
    if check_text(GOOD):
        failed.append(f"good file reported: {check_text(GOOD)}")
    for name, (text, expected) in cases.items():
        found = check_text(text)
        if not any(expected in message and number >= 1 for number, message in found):
            failed.append(f"{name}: expected a failure containing {expected!r}, got {found}")
    if failed:
        for line in failed:
            print(f"check_npm_workflow: self-test FAILED: {line}", file=sys.stderr)
        return 1
    print(f"check_npm_workflow: self-test passed ({len(cases)} failure cases and one good file)")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    path = argv[0] if argv else DEFAULT_PATH
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    failures = check_text(text)
    for number, message in failures:
        print(f"{path}:{number}: {message}", file=sys.stderr)
    if failures:
        return 1
    print(f"check_npm_workflow: {path} passes")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
