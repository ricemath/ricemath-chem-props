"""Check the user pages of the repository (standard library only).

Usage: python3 -I tools/check_pages.py [--self-test]
Reads docs/pages/functions.md and every page that has the line "<!-- user-page -->".
"""

import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-chem-props/blob/main/"
UC = "docs/pages/under-construction.md#"
LANGS = [
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R (under construction)", UC + "r"),
    ("Perl", "docs/perl.md"),
    ("Java (under construction)", UC + "java"),
    ("Ada (under construction)", UC + "ada"),
    ("Kotlin (under construction)", UC + "kotlin"),
    ("Fortran (under construction)", UC + "fortran"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET (under construction)", UC + "csharp"),
    ("Excel", "docs/excel.md"),
    ("PHP (under construction)", UC + "php"),
    ("Swift (under construction)", UC + "swift"),
    ("Visual Basic (under construction)", UC + "vb"),
]
LANGUAGES_LINE = "**Languages:** " + " | ".join(f"[{n}]({BASE}{p})" for n, p in LANGS)
MARKER = "<!-- user-page -->"
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n"
    f"{MARKER}\n"
)
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
SECTION_PARTS = [
    "**In plain words:**",
    "**Inputs:**",
    "**Result:**",
    "**It fails when:**",
    "**Method:**",
]
SPECIAL = ("docs/pages/functions.md", "docs/pages/under-construction.md")


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def squash(text: str) -> str:
    """Collapse white space."""
    return " ".join(text.split())


def crate_functions(root: Path) -> list[str]:
    """Lower-case names that the crate root exports with `pub use`."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    names = []
    for match in re.finditer(r"^pub use [a-z_0-9]+::(\{[^}]*\}|\w+);", text, re.MULTILINE):
        for word in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", match.group(1)):
            if word[0].islower() and word not in names:
                names.append(word)
    return names


def sections(text: str) -> dict[str, str]:
    """Map the header of each `###` section to its body."""
    parts = re.split(r"^### +(.+)$", text, flags=re.MULTILINE)
    return {parts[i].strip().strip("`"): parts[i + 1] for i in range(1, len(parts) - 1, 2)}


def plain_words(body: str) -> str:
    """Return the plain-words paragraph of one section."""
    match = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|$)", body, re.DOTALL)
    return squash(match.group(1)) if match else ""


def check_functions_page(root: Path, funcs: list[str]) -> tuple[list[str], dict[str, str]]:
    """Check the section of each function; return errors and plain words."""
    errors = []
    path = root / "docs/pages/functions.md"
    if not path.exists():
        return ["docs/pages/functions.md: the page is missing"], {}
    secs = sections(path.read_text(encoding="utf-8"))
    words = {}
    for name in funcs:
        body = secs.get(name)
        if body is None:
            errors.append(f"docs/pages/functions.md: no '### {name}' header")
            continue
        words[name] = plain_words(body)
        errors += [
            f"docs/pages/functions.md: section {name} has no {part}"
            for part in SECTION_PARTS
            if part not in body
        ]
    return errors, words


def check_layout(rel: str, text: str) -> list[str]:
    """Check the Languages line, footer, release notes and banned text."""
    errors = []
    if LANGUAGES_LINE not in text.splitlines():
        errors.append("the Languages line is missing or not exact")
    if FOOTER not in text + "\n":
        errors.append("the footer text is missing or not exact")
    if rel not in SPECIAL and not re.search(r"^## Release notes\s*$", text, re.MULTILINE):
        errors.append("'## Release notes' is missing")
    body = text
    cut = text.rfind("\n## Technical notes")
    if cut >= 0 and "\n## " not in text[cut + 5 :]:
        body = text[:cut]
    errors += [f"banned text '{word}'" for word in BANNED if word in body]
    return errors


def check_page(rel: str, text: str, funcs: list[str], words: dict[str, str]) -> list[str]:
    """Check one user page."""
    errors = check_layout(rel, text)
    if rel not in SPECIAL:
        skipped = set()
        for match in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
            skipped.update(norm(w) for w in re.findall(r"[A-Za-z_]\w*", match.group(1)))
        tokens = {norm(t) for t in re.findall(r"[A-Za-z]\w*", text)}
        squashed = squash(text)
        for name in funcs:
            key = norm(name)
            if key in skipped or "new" + key in skipped or not words.get(name):
                continue
            if key not in tokens and "new" + key not in tokens:
                errors.append(
                    f"function {name} is not documented and not in 'Not in this language'"
                )
            elif words[name] not in squashed:
                errors.append(f"function {name} has changed plain words")
    return [f"{rel}: {e}" for e in errors]


def page_list(root: Path) -> list[str]:
    """List the pages that may be user pages."""
    names = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
    for pattern in ("docs/*.md", "docs/pages/*.md"):
        names += sorted(str(p.relative_to(root)) for p in root.glob(pattern))
    return [n for n in names if (root / n).exists()]


def run(root: Path) -> list[str]:
    """Return all faults of the pages under root."""
    funcs = crate_functions(root)
    errors, words = check_functions_page(root, funcs)
    for rel in page_list(root):
        text = (root / rel).read_text(encoding="utf-8")
        if MARKER in text.splitlines():
            errors.extend(check_page(rel, text, funcs, words))
    return errors


def write(root: Path, rel: str, content: str) -> None:
    """Write a file under root."""
    path = root / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content, encoding="utf-8")


def self_test() -> int:
    """Run each fault case against a temporary repository."""
    funcs_md = (
        "# t\n\n### foo_bar\n\n**In plain words:** Tells you foo.\n\n**Inputs:** x\n\n"
        "**Result:** y\n\n**It fails when:** z\n\n**Method:** m\n\n"
        + LANGUAGES_LINE
        + "\n\n"
        + FOOTER
    )
    good = (
        "# Page\n\n" + LANGUAGES_LINE + "\n\n### FooBar\n\n"
        "**In plain words:** Tells you foo.\n\n## Release notes\n\nNone.\n\n" + FOOTER
    )
    tech = good.replace(FOOTER, "") + "## Technical notes\n\nPLAN.md\n\n" + FOOTER
    cases = {
        "good": (good, None),
        "no-function": (good.replace("FooBar", "Other"), "not documented"),
        "not-in-language": (good.replace("### FooBar", "Not in this language: FooBar"), None),
        "changed-words": (good.replace("Tells you foo", "Tells you bar"), "changed plain words"),
        "no-footer": (good.replace("justanyone.com", "example.com"), "footer"),
        "no-languages": (good.replace("**Languages:**", "**Tongues:**"), "Languages line"),
        "no-release-notes": (good.replace("## Release notes", "## News"), "Release notes"),
        "banned": (good.replace("None.", "See PLAN.md."), "banned text 'PLAN.md'"),
        "technical-notes": (tech, None),
    }
    failed = []
    for label, (page, expect) in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "src/lib.rs", "pub use a::{FooBar, foo_bar};\n")
            write(root, "docs/pages/functions.md", funcs_md)
            write(root, "docs/go.md", page)
            errors = run(root)
            if expect is None:
                ok = not errors
            else:
                ok = any("docs/go.md" in e and expect in e for e in errors)
            if not ok:
                failed.append(f"{label}: {errors}")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        write(root, "src/lib.rs", "pub use a::{foo_bar};\n")
        write(root, "docs/pages/functions.md", "# t\n")
        if not any("no '### foo_bar' header" in e for e in run(root)):
            failed.append("functions page without header was not found")
    print("\n".join("self-test FAIL: " + f for f in failed) or "check_pages self-test: ok")
    return 1 if failed else 0


def main() -> int:
    """Run the check or its self-test."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    errors = run(Path(__file__).resolve().parent.parent)
    print("\n".join("check_pages: ERROR: " + e for e in errors) or "check_pages: ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
