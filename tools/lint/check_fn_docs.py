"""Require Usage, Examples, See also, and fallible-function Errors rustdoc sections."""

from __future__ import annotations

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PUBLIC_FN = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)")
LITERAL = re.compile(r"""(?:b?r(\#*)".*?"\1|b?"(?:\\.|[^"\\])*"|b?'(?:\\.|[^'\\\n])')""", re.DOTALL)


def code_only(text: str) -> str:
    """Mask Rust comments and literals while retaining offsets and line numbers."""
    parts = []
    offset = 0
    while offset < len(text):
        end = offset + 1
        if text.startswith("//", offset):
            end = text.find("\n", offset)
            if end < 0:
                end = len(text)
        elif text.startswith("/*", offset):
            end = offset + 2
            depth = 1
            while end < len(text) and depth:
                if text.startswith("/*", end):
                    depth += 1
                    end += 2
                elif text.startswith("*/", end):
                    depth -= 1
                    end += 2
                else:
                    end += 1
        else:
            literal = LITERAL.match(text, offset)
            if literal:
                end = literal.end()
            else:
                parts.append(text[offset])
                offset = end
                continue
        parts.append(re.sub(r"[^\n]", " ", text[offset:end]))
        offset = end
    return "".join(parts)


def doc_sections(text: str, code: str, start: int) -> set[str]:
    """Read the attached triple-slash block, allowing intervening attributes."""
    lines = text[:start].splitlines()
    masked = code[:start].splitlines()
    docs = []
    depth = 0
    for line, plain in reversed(list(zip(lines, masked, strict=True))):
        stripped = line.strip()
        if depth or plain.rstrip().endswith("]"):
            depth += plain.count("]") - plain.count("[")
        elif stripped.startswith("///") and not stripped.startswith("////"):
            docs.append(stripped[3:].strip())
        elif stripped:
            break
    sections = set()
    fence = ""
    for line in reversed(docs):
        marker = re.match(r"(`{3,}|~{3,})", line)
        if marker:
            token = marker.group()
            if not fence:
                fence = token
            elif token.startswith(fence):
                fence = ""
        elif not fence and line.startswith("# "):
            sections.add(line[2:].strip())
    return sections


def returns_result(signature: str) -> bool:
    """Recognize a Result return type, including a qualified path."""
    # Generic bounds may contain Fn(...) before the actual parameter list.
    angles = 0
    depth = 0
    previous = ""
    for offset, char in enumerate(signature):
        if not depth:
            if char == "<":
                angles += 1
            elif char == ">" and previous != "-":
                angles -= 1
        if char == "(" and (depth or not angles):
            depth += 1
        elif char == ")" and depth:
            depth -= 1
            if depth == 0:
                tail = signature[offset + 1 :]
                return bool(re.match(r"\s*->\s*(?:\w+\s*::\s*)*Result\b", tail))
        previous = char
    return False


def check_source(path: Path, text: str) -> list[str]:
    """Return file:line diagnostics for each public function missing sections."""
    code = code_only(text)
    faults = []
    for item in PUBLIC_FN.finditer(code):
        end = code.find("{", item.end())
        signature = code[item.end() : end if end >= 0 else len(code)]
        required = ["Usage", "Examples", "See also"]
        if returns_result(signature):
            required.append("Errors")
        sections = doc_sections(text, code, item.start())
        missing = [f"# {section}" for section in required if section not in sections]
        if missing:
            line = text.count("\n", 0, item.start()) + 1
            faults.append(f"{path}:{line}: {item.group(1)}: missing {', '.join(missing)}")
    return faults


def main() -> int:
    """Check every Rust module in the crate without external dependencies."""
    faults = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit the documentation of their plain functions.
        if path.parent.name != "generated":
            faults.extend(check_source(path.relative_to(ROOT), path.read_text(encoding="utf-8")))
    if faults:
        print("\n".join(faults))
        return 1
    print("function rustdoc sections: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
