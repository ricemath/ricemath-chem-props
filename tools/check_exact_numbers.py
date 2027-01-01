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
MARK = re.compile(r"^(cited|exact-ok)(-begin|-end)?(?::(.*))?$")


def block_end(text: str, start: int) -> int:
    """Find the end of a Rust block comment, including nested comments."""
    depth = 1
    pos = start + 2
    while pos < len(text) and depth:
        if text.startswith("/*", pos):
            depth += 1
            pos += 2
        elif text.startswith("*/", pos):
            depth -= 1
            pos += 2
        else:
            pos += 1
    return pos


def lex(text: str) -> tuple[list[tuple[int, str]], dict[int, str], str]:
    """Collect number tokens and line comments, masking non-code text."""
    numbers: list[tuple[int, str]] = []
    comments: dict[int, str] = {}
    masked = list(text)
    pos, line = 0, 1
    previous = ""
    while pos < len(text):
        end = ignored_end(text, pos)
        if end > pos:
            if text.startswith("//", pos):
                comments[line] = text[pos + 2 : end].strip()
            masked[pos:end] = ["\n" if c == "\n" else " " for c in text[pos:end]]
        else:
            pattern = INTEGER if previous == "." else NUMBER
            match = pattern.match(text, pos) or IDENTIFIER.match(text, pos)
            end = match.end() if match else pos + 1
            if text.startswith("..", pos):
                end = pos + (3 if text.startswith("..=", pos) else 2)
            token = text[pos:end]
            if token[0].isdigit():
                numbers.append((line, token))
            if not token.isspace():
                previous = token
        line += text.count("\n", pos, end)
        pos = end
    return numbers, comments, "".join(masked)


def ignored_end(text: str, pos: int) -> int:
    """Return the end of a comment or string/character token, or the position."""
    if text.startswith("//", pos):
        end = text.find("\n", pos)
        return len(text) if end < 0 else end
    if text.startswith("/*", pos):
        return block_end(text, pos)
    match = IGNORED.match(text, pos)
    return match.end() if match else pos


def is_exact(token: str) -> bool:
    """Decide decimal rational exactness without any binary floating conversion."""
    if token.lower().startswith(("0x", "0o", "0b")) or re.fullmatch(
        r"[0-9][0-9_]*(?:[ui](?:8|16|32|64|128|size))?", token
    ):
        return True
    value = re.sub(r"f(?:32|64)$", "", token).replace("_", "")
    denominator = Fraction(Decimal(value)).denominator
    return denominator & (denominator - 1) == 0


def marked_lines(comments: dict[int, str], stop: int, path: str) -> tuple[set[int], list[str]]:
    """Validate marks and identify the lines covered by cited or exact-ok marks."""
    allowed: set[int] = set()
    active: set[str] = set()
    errors: list[str] = []
    for line in range(1, stop):
        match = MARK.fullmatch(comments.get(line, ""))
        if match:
            kind, ending, reason = match.groups()
            if ending == "-end" and reason is None:
                active.discard(kind)
            elif reason is None or not reason.strip():
                errors.append(f"{path}:{line}: {kind}{ending or ''}: mark needs text")
            elif ending == "-begin":
                active.add(kind)
            else:
                allowed.add(line)
        if active:
            allowed.add(line)
    return allowed, errors


def check_text(text: str, path: str) -> list[str]:
    """Return diagnostics for unmarked inexact decimals before the test section."""
    numbers, comments, code = lex(text)
    lines = code.splitlines()
    stop = next(
        (i for i, line in enumerate(lines, 1) if line.strip() == "#[cfg(test)]"),
        len(lines) + 1,
    )
    allowed, errors = marked_lines(comments, stop, path)
    errors.extend(
        f"{path}:{line}: literal {token} is not exact; use a fraction or mark"
        for line, token in numbers
        if line < stop and line not in allowed and not is_exact(token)
    )
    return errors


def self_test() -> None:
    """Exercise every required passing and failing lexical form in memory."""
    passes = [
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7 + 0xFF + 0b1 + 0o7 + 1_000",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "fn f<'a>(x: &'a f64) {}",
        "3usize + 4isize + 7_i128 + 1..=2",
        "'x'; b'x'; '\\n'; '\\u{0030}'; 1.0",
        'r##"0.1 "# 0.2"##; br#"0.3"#; b"0.1"',
        '"text\n#[cfg(test)]\ntext"; 1.0',
    ]
    failures = [
        "0.3333333333333333",
        "0.1_f64",
        "0.1f32",
        "1e-7",
        "2.5e-3",
        "3.1_41",
        "1_000.1",
        "1.1e0",
        "0.1; // cited:",
        "0.1; // exact-ok:",
        "// cited-begin:",
        "// cited-begin: source\n0.1\n// cited-end\n0.1",
        "0.1; // note: cited: x",
        "// exact-ok-begin:",
        "// cited-end:",
        "// exact-ok-end:",
        "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.1",
        "0..1.1",
        "0..=1.1",
        '"text\n#[cfg(test)]\ntext"; 0.1',
        'r##"0.1"##; 0.2',
        "/* text\n#[cfg(test)]\n*/ 0.1",
        "0.1; // cited:   ",
    ]
    for text in passes:
        assert not check_text(text, "memory.rs"), text
    for text in failures:
        assert check_text(text, "memory.rs"), text
    assert check_text("\n0.3333333333333333", "memory.rs") == [
        "memory.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    ]
    print("check_exact_numbers self-test: ok")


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
