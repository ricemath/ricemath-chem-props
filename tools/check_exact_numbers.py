# Exact numbers stay integer fractions; cited marks measured values, exact-ok marks limits/tables.
"""Check scoped Rust decimal tokens without rounding their decimal values."""

from __future__ import annotations

import argparse
import re
import sys
from decimal import Decimal
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NUMBER = re.compile(
    r"(?:0[xX][0-9a-fA-F_]+|0[oO][0-7_]+|0[bB][01_]+)\w*"
    r"|[0-9][0-9_]*(?:\.(?:[0-9][0-9_]*|(?![.\w])))?"
    r"(?:[eE][+-]?[0-9_]+)?(?:[a-zA-Z][a-zA-Z0-9_]*)?"
)
INTEGER = re.compile(r"[0-9][0-9_]*")
IGNORED = re.compile(
    r'(?P<raw>(?:br|cr|r)(?P<hashes>\#*)".*?"(?P=hashes))'
    r'|(?:b|c)?"(?:\\.|[^"\\])*"'
    r"|'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'",
    re.DOTALL,
)
IDENTIFIER = re.compile(r"[^\W\d]\w*", re.UNICODE)
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?:(.*)$")


def self_test() -> None:
    """Exercise every required passing and failing lexical form in memory."""
    assert not check_text("1.0 / 3.0", "memory.rs")
    assert check_text("0.3333333333333333", "memory.rs") == [
        "memory.rs:1: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


def check_text(text: str, path: str) -> list[str]:
    """Return source diagnostics (implementation follows the failing test)."""
    return []


def main() -> int:
    """Run the in-memory test or check the repository scope."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        return 0
    errors = []
    for name in (ROOT / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not name.strip():
            continue
        path = ROOT / name
        if not path.is_file():
            errors.append(f"{name}: scope path is not a file")
            break
        errors.extend(check_text(path.read_text(encoding="utf-8"), name))
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
