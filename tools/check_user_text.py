"""Check that user-facing text has no internal work words (standard library only).

Usage: python3 -I tools/check_user_text.py [--self-test]

Reads README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/ (source, via, read, locator, note) and
the doc comments of src/. It does not read cobol/, code blocks, PROVENANCE.md, PLAN.md,
docs/planning/, docs/expansion/ or docs/sources/. It fails, with file and line, on:
  - "plan row" or "plan rows";
  - a task name: CHEMPROPS- followed by at least three more capital words joined by "-";
  - "Row " or "task " before a task name that starts with CHEMPROPS-.
"""

import re
import sys
import tempfile
from pathlib import Path

PLAN_ROW = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME = re.compile(r"\bCHEMPROPS(?:-[A-Z0-9]+){3,}")
ROW_BEFORE_TASK = re.compile(r"\b(?:Row|task) `?CHEMPROPS-")
CITATION_KEY = re.compile(r"^(\s*)(source|via|read|locator|note):(.*)$")
DOC_COMMENT = re.compile(r"^\s*//[!/]\s?(.*)$")
FENCE = re.compile(r"^\s*(```|~~~)")

# Work notes in docs/ that no page links to. Each entry is a file name and the reason
# it is left out of the check. Empty: every checked file is read.
WORK_NOTES: dict[str, str] = {}

CITATION_SPEC_GLOB = "spec/*.yaml"


def scan_lines(label: str, lines: list[str]) -> list[str]:
    """Return findings for lines of plain text (code blocks are skipped by the caller)."""
    found = []
    for number, text in enumerate(lines, 1):
        if PLAN_ROW.search(text):
            found.append(f"{label}:{number}: 'plan row' is internal wording")
        if TASK_NAME.search(text):
            found.append(f"{label}:{number}: a task name is internal wording")
        if ROW_BEFORE_TASK.search(text):
            found.append(f"{label}:{number}: 'Row' or 'task' before a task name")
    return found


def markdown_lines(text: str) -> list[str]:
    """Return the lines outside fenced code blocks; fenced lines become empty."""
    lines = []
    fenced = False
    for line in text.splitlines():
        if FENCE.match(line):
            fenced = not fenced
            lines.append("")
            continue
        lines.append("" if fenced else line)
    return lines


def citation_lines(text: str) -> list[str]:
    """Return the text of citation fields of a spec file, one entry per line."""
    out = []
    lines = text.splitlines()
    for index, line in enumerate(lines):
        match = CITATION_KEY.match(line)
        if not match:
            continue
        indent = len(match.group(1))
        out.append(match.group(3))
        for follow in lines[index + 1 :]:
            if follow.strip() and (len(follow) - len(follow.lstrip())) <= indent:
                break
            out.append(follow)
    return out


def comment_lines(text: str) -> list[str]:
    """Return the text of each doc comment line; other lines become empty."""
    out = []
    for line in text.splitlines():
        match = DOC_COMMENT.match(line)
        out.append(match.group(1) if match else "")
    return out


def repo_files(root: Path) -> list[tuple[str, list[str]]]:
    """Return (label, lines) for every checked file under root."""
    root = Path(root)
    names = ["README.md", "CHANGELOG.md"]
    names += [str(p.relative_to(root)) for p in sorted(root.glob("*/README.md"))]
    names += [str(p.relative_to(root)) for p in sorted(root.glob("docs/*.md"))]
    for folder in ("docs/pages", "docs/guide", "docs/validation"):
        if (root / folder).is_dir():
            names += [str(p.relative_to(root)) for p in sorted((root / folder).rglob("*.md"))]
    out = [
        (name, markdown_lines((root / name).read_text(encoding="utf-8")))
        for name in names
        if name not in WORK_NOTES and (root / name).is_file()
    ]
    out.extend(
        (str(path.relative_to(root)), citation_lines(path.read_text(encoding="utf-8")))
        for path in sorted(root.glob(CITATION_SPEC_GLOB))
    )
    out.extend(
        (str(path.relative_to(root)), comment_lines(path.read_text(encoding="utf-8")))
        for path in sorted((root / "src").glob("*.rs"))
    )
    return out


def self_test() -> int:
    """Check the scanner on fixed samples and on a temporary repository tree."""
    failures = []

    def expect(text: str, *, want_findings: bool) -> None:
        got = scan_lines("sample", text.splitlines())
        if bool(got) != want_findings:
            failures.append((text, got))

    expect("the plan row is done", want_findings=True)
    expect("see the plan rows", want_findings=True)
    expect("task `CHEMPROPS-INVERSES-MIXTURES-RS` writes this", want_findings=True)
    expect("Row CHEMPROPS-AB-CD-EF writes this", want_findings=True)
    expect("the names RM-ACCOUNT-OK and RM-LEDGER-FILE are COBOL names", want_findings=False)
    expect("the specification is in spec/mixture.yaml", want_findings=False)

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "docs").mkdir()
        (root / "src").mkdir()
        (root / "spec").mkdir()
        (root / "README.md").write_text("A plan row here.\n", encoding="utf-8")
        (root / "docs" / "a.md").write_text(
            "Good text.\n```\nplan row inside code is skipped\n```\n", encoding="utf-8"
        )
        (root / "src" / "m.rs").write_text(
            "//! The tests are in `tests/m.rs`.\n"
            "//! Row `CHEMPROPS-INVERSES-MIXTURES-RS` writes this.\n",
            encoding="utf-8",
        )
        (root / "spec" / "m.yaml").write_text(
            "row: CHEMPROPS-INVERSES-MIXTURES-RS\nsource: RM-LEDGER-FILE\n", encoding="utf-8"
        )
        found = []
        for label, lines in repo_files(root):
            found += scan_lines(label, lines)
        flagged = {f.split(":")[0] for f in found}
        if flagged != {"README.md", "src/m.rs"}:
            failures.append(("fixture scan", found))

    for failure in failures:
        print("self-test FAILED:", failure, file=sys.stderr)
    if failures:
        return 1
    print("self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test with --self-test, otherwise check the repository."""
    if "--self-test" in argv:
        return self_test()
    root = Path(__file__).resolve().parent.parent
    found = []
    for label, lines in repo_files(root):
        found += scan_lines(label, lines)
    for line in found:
        print(line, file=sys.stderr)
    if found:
        return 1
    print("user text ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
