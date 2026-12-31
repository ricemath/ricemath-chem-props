"""Check user pages (standard library only): python3 -I tools/check_pages.py [--self-test]."""

import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-chem-props/blob/main/"
LANGS = (
    "Rust|README.md;Go|go/README.md;Python|python/README.md;"
    "JavaScript and TypeScript|wasm/js/README.md;C|docs/c-api.md;R|r/README.md;"
    "Perl|docs/perl.md;Java|java/README.md;Ada|docs/ada.md;Kotlin|kotlin/README.md;"
    "Fortran|fortran/README.md;COBOL|cobol/README.md;MATLAB and Octave|docs/matlab.md;"
    "C# and .NET|csharp/README.md;Excel|docs/excel.md;PHP|php/README.md;"
    "Swift|swift/README.md;Visual Basic|vb/README.md"
)


def language_entry(item: str) -> str:
    """Return the Markdown link of one language."""
    name, path = item.split("|")
    return f"[{name}]({BASE}{path})"


LANGUAGES_LINE = "**Languages:** " + " | ".join(language_entry(i) for i in LANGS.split(";"))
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
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture"]
BANNED += ["route O", "route X", "not yet published", "names no overlap"]
SECTION_PARTS = [
    f"**{n}:**" for n in ("In plain words", "Inputs", "Result", "It fails when", "Method")
]
GUIDE = "docs/guide/numbers-with-an-uncertainty.md"
SPECIAL = ("docs/pages/functions.md", "docs/pages/under-construction.md", GUIDE)


def norm(name: str) -> str:
    """Compare names without case and without underscores."""
    return name.replace("_", "").lower()


def crate_functions(root: Path) -> list[str]:
    """Lower-case names that the crate root exports with `pub use`."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    # Generated forms inherit the page of their plain functions.
    generated = {
        name
        for path in (root / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    names = []
    for match in re.finditer(r"^pub use [a-z_0-9]+::(\{[^}]*\}|\w+);", text, re.MULTILINE):
        for word in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", match.group(1)):
            if word[0].islower() and word not in names and word not in generated:
                names.append(word)
    return names


def sections(text: str) -> dict[str, str]:
    """Map the header of each `###` section to its body."""
    parts = re.split(r"^### +(.+)$", text, flags=re.MULTILINE)
    return {parts[i].strip().strip("`"): parts[i + 1] for i in range(1, len(parts) - 1, 2)}


def plain_words(body: str) -> str:
    """Return the plain-words paragraph of one section."""
    match = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|$)", body, re.DOTALL)
    return " ".join(match.group(1).split()) if match else ""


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


PREP = "<!-- package: in preparation -->"
STRICT_PAGES = ("r/README.md", "fortran/README.md", "cobol/README.md")


def page_functions(root: Path) -> list[str]:
    """Names in the `###` headers of docs/pages/functions.md (a header may hold several)."""
    path = root / "docs/pages/functions.md"
    names: list[str] = []
    if path.exists():
        for head in sections(path.read_text(encoding="utf-8")):
            for raw in head.split(","):
                word = raw.strip().strip("`")
                if re.fullmatch(r"[a-z][a-z0-9_]*", word) and word not in names:
                    names.append(word)
    return names


def check_strict(rel: str, text: str, root: Path) -> list[str]:
    """Check that each function has a section or is on the 'Not in this language' line.

    The plain words must be the same as on functions.md.
    """
    names = page_functions(root)
    _, words = check_functions_page(root, names)
    have = {norm(h): b for h, b in sections(text).items()}
    skipped: set[str] = set()
    for match in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        skipped.update(norm(w) for w in re.findall(r"[A-Za-z_]\w*", match.group(1)))
    errors = []
    for name in names:
        key = norm(name)
        if key in have:
            if words.get(name) and plain_words(have[key]) != words[name]:
                errors.append(f"function {name} has changed plain words")
        elif key not in skipped:
            errors.append(f"function {name} has no section and is not in 'Not in this language'")
    return [f"{rel}: {e}" for e in errors]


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
    if rel not in SPECIAL and PREP not in text.splitlines():
        skipped = set()
        for match in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
            skipped.update(norm(w) for w in re.findall(r"[A-Za-z_]\w*", match.group(1)))
        tokens = {norm(t) for t in re.findall(r"[A-Za-z]\w*", text)}
        squashed = " ".join(text.split())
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


# A user page must not say that a package is missing from a registry: a published
# package keeps its page for ever, so such a sentence would stay untrue.
ABSENT_IN_REGISTRY = re.compile(
    r"\bnot (?:yet )?(?:on|in)\s+(?:the\s+)?(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)


def user_page_names(root: Path) -> list[str]:
    """Paths of the user pages that exist under root."""
    names = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
    names += ["java/README.md", "csharp/README.md", "r/README.md"]
    names += ["fortran/README.md", "cobol/README.md", GUIDE]
    names += ["kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"]
    for pattern in ("docs/*.md", "docs/pages/*.md"):
        names += sorted(str(p.relative_to(root)) for p in root.glob(pattern))
    return [n for n in names if (root / n).exists()]


def check_registry_text(rel: str, text: str) -> list[str]:
    """Name each sentence of a user page that says a package is absent from a registry."""
    return [
        f"{rel}: says '{m.group(0)}' (an install text must be true after publication; "
        "give the install command and the build steps instead)"
        for m in ABSENT_IN_REGISTRY.finditer(text)
    ]


def run(root: Path) -> list[str]:
    """Return all faults of the pages under root."""
    funcs = crate_functions(root)
    errors, words = check_functions_page(root, funcs)
    for rel in user_page_names(root):
        errors.extend(check_registry_text(rel, (root / rel).read_text(encoding="utf-8")))
    for rel in user_page_names(root):
        text = (root / rel).read_text(encoding="utf-8")
        if MARKER in text.splitlines():
            errors.extend(check_page(rel, text, funcs, words))
            if rel in STRICT_PAGES:
                errors.extend(check_strict(rel, text, root))
    return errors


def write(root: Path, rel: str, content: str) -> None:
    """Write a file under root."""
    (root / rel).parent.mkdir(parents=True, exist_ok=True)
    (root / rel).write_text(content, encoding="utf-8")


def self_test() -> int:
    """Run each fault case against a temporary repository."""
    pw = "**In plain words:** Tells you foo.\n\n"
    funcs_md = "# t\n\n### foo_bar\n\n" + pw + "**Inputs:** x\n\n**Result:** y\n\n"
    funcs_md += "**It fails when:** z\n\n**Method:** m\n\n" + LANGUAGES_LINE + "\n\n" + FOOTER
    good = "# Page\n\n" + LANGUAGES_LINE + "\n\n### FooBar\n\n" + pw
    good += "## Release notes\n\nNone.\n\n" + FOOTER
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
        "no-header": (good.replace("### FooBar", "").replace(pw, ""), "not documented"),
    }
    body = PREP + "\n\nThe Kotlin package is in preparation.\n\n"
    prep = good.replace("### FooBar\n\n" + pw, body)
    cases["in-preparation"] = (prep, None)
    cases["no-longer-in-preparation"] = (prep.replace(PREP, ""), "not documented")
    cases["registry-absent"] = (good + "\nThe package is not on NuGet yet.\n", "docs/go.md")
    cases["registry-absent-pypi"] = (good + "\nNot on PyPI yet.\n", "Not on PyPI")
    cases["registry-present"] = (good + "\nThe package is on NuGet.\n", None)
    failed = []
    for label, (page, expect) in cases.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "src/lib.rs", "pub use a::{FooBar, foo_bar};\n")
            write(root, "docs/pages/functions.md", funcs_md)
            write(root, "docs/go.md", page)
            errors = run(root)
            if not (not errors if expect is None else any(expect in e for e in errors)):
                failed.append(f"{label}: {errors}")
    strict = {
        "strict-good": (good.replace("### FooBar", "### foo_bar"), None),
        "strict-no-section": (good.replace("### FooBar", "### Other"), "no section"),
        "strict-not-in-language": (
            good.replace("### FooBar", "Not in this language: `foo_bar`."),
            None,
        ),
        "strict-changed-words": (
            good.replace("### FooBar", "### foo_bar").replace("Tells you foo", "Tells you bar"),
            "changed plain words",
        ),
    }
    for label, (page, expect) in strict.items():
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            write(root, "src/lib.rs", "pub use a::{FooBar};\n")
            write(root, "docs/pages/functions.md", funcs_md)
            write(root, "r/README.md", page)
            errors = run(root)
            if not (not errors if expect is None else any(expect in e for e in errors)):
                failed.append(f"{label}: {errors}")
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
