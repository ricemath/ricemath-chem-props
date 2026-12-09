#!/usr/bin/env python3
"""Gate check for GitHub Actions pins.

Fails when a workflow file pins pypa/gh-action-pypi-publish to the commit
aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b, which does not exist in that
repository, or when a `uses: owner/repo@<ref>` line has a ref that is not a
40-character lowercase hex commit sha. Offline: it never calls GitHub.

Usage:
  python3 -I tools/check_action_pins.py              scan .github/workflows
  python3 -I tools/check_action_pins.py FILE...      scan the given files
  python3 -I tools/check_action_pins.py --self-test  run the built-in cases
"""

import re
import sys
from pathlib import Path

RETIRED_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES_RE = re.compile(r"^\s*(?:-\s*)?uses:\s*([\w.-]+/[\w.-]+(?:/[\w./-]+)?)@(\S+)")
SHA_RE = re.compile(r"[0-9a-f]{40}")
ROOT = Path(__file__).resolve().parent.parent


def check_text(name, text):
    """Return a list of 'file:line: message' errors for one workflow text."""
    errors = []
    for number, line in enumerate(text.splitlines(), start=1):
        if RETIRED_PIN in line:
            errors.append(f"{name}:{number}: pins retired commit {RETIRED_PIN} "
                          "(does not exist; use 7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3)")
            continue
        match = USES_RE.match(line)
        if match and not SHA_RE.fullmatch(match.group(2)):
            errors.append(f"{name}:{number}: {match.group(1)}@{match.group(2)} is not a 40-char lowercase hex sha")
    return errors


def self_test():
    good = "jobs:\n  publish:\n    steps:\n      - uses: pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3\n"
    bad_pin = good.replace("7245906fb61fa33a13554f9d5fb856fe61758086", "aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b")
    short_sha = good.replace("7245906fb61fa33a13554f9d5fb856fe61758086", "7245906fb61fa33a")
    cases = [
        ("bad pin", bad_pin, 1),
        ("short sha", short_sha, 1),
        ("correct file", good, 0),
    ]
    failures = []
    for label, text, expected in cases:
        found = check_text("self-test", text)
        if len(found) != expected:
            failures.append(f"{label}: expected {expected} error(s), got {found}")
    if failures:
        for failure in failures:
            print(f"check_action_pins: self-test FAILED: {failure}", file=sys.stderr)
        return 1
    print("check_action_pins: self-test ok (3 cases)")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if argv and argv[0].startswith("--"):
        print(f"check_action_pins: unknown option {argv[0]}", file=sys.stderr)
        return 2
    paths = [Path(a) for a in argv] if argv else sorted(
        list((ROOT / ".github" / "workflows").glob("*.yml")) +
        list((ROOT / ".github" / "workflows").glob("*.yaml")))
    errors = []
    for path in paths:
        try:
            text = path.read_text(encoding="utf-8")
        except OSError as error:
            print(f"check_action_pins: cannot read {path}: {error}", file=sys.stderr)
            return 1
        errors.extend(check_text(str(path), text))
    for error in errors:
        print(f"check_action_pins: {error}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_action_pins: {len(paths)} workflow file(s) pinned by full sha")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
