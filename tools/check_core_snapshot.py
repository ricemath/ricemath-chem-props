"""Check the vendored copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test
Each `file <sha256> <path>` line must match one regular file. A missing, extra, changed or
linked file fails and is named.
"""

import hashlib
import os
import shutil
import sys

DEFAULT = "vendor/generated/num-core"


def check(folder):
    """Return a list of problems (each names a file)."""
    problems = []
    listed = {}
    try:
        with open(os.path.join(folder, "SNAPSHOT"), encoding="utf-8") as fh:
            for line in fh:
                parts = line.rstrip("\n").split(" ", 2)
                if len(parts) == 3 and parts[0] == "file":
                    listed[parts[2]] = parts[1]
    except OSError as err:
        return [f"SNAPSHOT: {err}"]
    for rel, digest in sorted(listed.items()):
        path = os.path.join(folder, rel)
        if os.path.islink(path):
            problems.append(f"{rel}: is a link")
        elif not os.path.isfile(path):
            problems.append(f"{rel}: missing")
        else:
            with open(path, "rb") as fh:
                if hashlib.sha256(fh.read()).hexdigest() != digest:
                    problems.append(f"{rel}: changed")
    for root, dirs, files in os.walk(folder):
        for name in dirs + files:
            full = os.path.join(root, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                if rel not in listed:
                    problems.append(f"{rel}: extra link")
            elif os.path.isfile(full) and rel not in listed and rel != "SNAPSHOT":
                problems.append(f"{rel}: extra file")
    return problems


def self_test():
    """Run the checker on copies below target/."""
    base = os.path.join("target", "check_core_snapshot_selftest")
    shutil.rmtree(base, ignore_errors=True)
    cases = {
        "changed": lambda d: open(os.path.join(d, "src/lib.rs"), "ab").write(b" "),
        "missing": lambda d: os.remove(os.path.join(d, "NOTICE")),
        "extra": lambda d: open(os.path.join(d, "extra.txt"), "w").close(),
        "linked": lambda d: (
            os.remove(os.path.join(d, "NOTICE")),
            os.symlink("LICENSE-MIT", os.path.join(d, "NOTICE")),
        ),
    }
    shutil.copytree(DEFAULT, os.path.join(base, "ok"))
    if check(os.path.join(base, "ok")):
        print("self-test: clean copy failed")
        return 1
    for name, mutate in cases.items():
        d = os.path.join(base, name)
        shutil.copytree(DEFAULT, d)
        mutate(d)
        found = check(d)
        if not found:
            print(f"self-test: case {name} not detected")
            return 1
    shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot self-test ok")
    return 0


def main(argv):
    """Entry point."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    folder = argv[1] if len(argv) > 1 else DEFAULT
    problems = check(folder)
    for p in problems:
        print(f"check_core_snapshot: {p}")
    if problems:
        return 1
    print("check_core_snapshot ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
