"""Check the vendored copy of the shared number crate against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test
Each `file <sha256> <path>` line must match one regular file. A missing, extra, changed or
linked file fails and is named.
"""

import hashlib
import shutil
import sys
from pathlib import Path

DEFAULT = Path("vendor/generated/num-core")


def read_listed(folder: Path) -> dict[str, str]:
    """Return the path to digest map of the SNAPSHOT file."""
    listed: dict[str, str] = {}
    for line in (folder / "SNAPSHOT").read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            listed[parts[2]] = parts[1]
    return listed


def check_one(folder: Path, rel: str, digest: str) -> str | None:
    """Return a problem text for one listed file, or None."""
    path = folder / rel
    if path.is_symlink():
        return f"{rel}: is a link"
    if not path.is_file():
        return f"{rel}: missing"
    if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
        return f"{rel}: changed"
    return None


def check(folder: Path) -> list[str]:
    """Return a list of problems; each names a file."""
    try:
        listed = read_listed(folder)
    except OSError as err:
        return [f"SNAPSHOT: {err}"]
    found = [check_one(folder, rel, digest) for rel, digest in sorted(listed.items())]
    problems = [p for p in found if p]
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if rel in listed or rel == "SNAPSHOT" or (full.is_dir() and not full.is_symlink()):
            continue
        problems.append(f"{rel}: extra file")
    return problems


def mutate(folder: Path, case: str) -> None:
    """Break a copy in one way."""
    if case == "changed":
        with (folder / "src/lib.rs").open("ab") as fh:
            fh.write(b" ")
    elif case == "missing":
        (folder / "NOTICE").unlink()
    elif case == "extra":
        (folder / "extra.txt").write_text("", encoding="utf-8")
    else:
        (folder / "NOTICE").unlink()
        (folder / "NOTICE").symlink_to("LICENSE-MIT")


def self_test() -> int:
    """Run the checker on copies below target/."""
    base = Path("target/check_core_snapshot_selftest")
    shutil.rmtree(base, ignore_errors=True)
    shutil.copytree(DEFAULT, base / "ok")
    if check(base / "ok"):
        print("self-test: clean copy failed")
        return 1
    for case in ("changed", "missing", "extra", "linked"):
        copy = base / case
        shutil.copytree(DEFAULT, copy)
        mutate(copy, case)
        if not check(copy):
            print(f"self-test: case {case} not detected")
            return 1
    shutil.rmtree(base, ignore_errors=True)
    print("check_core_snapshot self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Entry point."""
    if argv[1:] == ["--self-test"]:
        return self_test()
    problems = check(Path(argv[1]) if len(argv) > 1 else DEFAULT)
    for p in problems:
        print(f"check_core_snapshot: {p}")
    if problems:
        return 1
    print("check_core_snapshot ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
