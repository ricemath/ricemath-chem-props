#!/usr/bin/env python3
"""Check the user pages of the repository (standard library only).

Usage: python3 -I tools/check_pages.py [--self-test]
Reads docs/pages/functions.md and every page that has the line "<!-- user-page -->".
"""
import glob
import os
import re
import sys
import tempfile

BASE = "https://github.com/ricemath/ricemath-chem-props/blob/main/"
UC = "docs/pages/under-construction.md#"
LANGS = [
    ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
    ("R (under construction)", UC + "r"), ("Perl", "docs/perl.md"),
    ("Java (under construction)", UC + "java"), ("Ada (under construction)", UC + "ada"),
    ("Kotlin (under construction)", UC + "kotlin"),
    ("Fortran (under construction)", UC + "fortran"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET (under construction)", UC + "csharp"), ("Excel", "docs/excel.md"),
    ("PHP (under construction)", UC + "php"), ("Swift (under construction)", UC + "swift"),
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
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
SECTION_PARTS = ["**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**",
                 "**Method:**"]
SPECIAL = ("docs/pages/functions.md", "docs/pages/under-construction.md")


def norm(name):
    return name.replace("_", "").lower()


def squash(text):
    return " ".join(text.split())


def crate_functions(root):
    """Lower-case names that the crate root exports with `pub use`."""
    with open(os.path.join(root, "src/lib.rs"), encoding="utf-8") as handle:
        text = handle.read()
    names = []
    for match in re.finditer(r"^pub use [a-z_0-9]+::(\{[^}]*\}|\w+);", text, re.M):
        for word in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", match.group(1)):
            if word[0].islower() and word not in names:
                names.append(word)
    return names


def sections(text):
    """Map the header of each `###` section to its body."""
    parts = re.split(r"^### +(.+)$", text, flags=re.M)
    return {parts[i].strip().strip("`"): parts[i + 1] for i in range(1, len(parts) - 1, 2)}


def plain_words(body):
    match = re.search(r"\*\*In plain words:\*\*(.*?)(?:\n\s*\n|$)", body, re.S)
    return squash(match.group(1)) if match else ""


def check_functions_page(root, funcs):
    errors = []
    path = os.path.join(root, "docs/pages/functions.md")
    if not os.path.exists(path):
        return ["docs/pages/functions.md: the page is missing"], {}
    with open(path, encoding="utf-8") as handle:
        secs = sections(handle.read())
    words = {}
    for name in funcs:
        body = secs.get(name)
        if body is None:
            errors.append(f"docs/pages/functions.md: no '### {name}' header")
            continue
        words[name] = plain_words(body)
        for part in SECTION_PARTS:
            if part not in body:
                errors.append(f"docs/pages/functions.md: section {name} has no {part}")
    return errors, words


def check_page(root, rel, text, funcs, words):
    errors = []

    def fail(message):
        errors.append(f"{rel}: {message}")

    if LANGUAGES_LINE not in text.splitlines():
        fail("the Languages line is missing or not exact")
    if FOOTER not in text + "\n":
        fail("the footer text is missing or not exact")
    if rel not in SPECIAL and not re.search(r"^## Release notes\s*$", text, re.M):
        fail("'## Release notes' is missing")
    body = text
    cut = text.rfind("\n## Technical notes")
    if cut >= 0 and "\n## " not in text[cut + 5:]:
        body = text[:cut]
    for word in BANNED:
        if word in body:
            fail(f"banned text '{word}'")
    if rel == "docs/pages/functions.md":
        return errors
    skipped = set()
    for match in re.finditer(r"^Not in this language:(.*)$", text, re.M):
        skipped.update(norm(w) for w in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", match.group(1)))
    tokens = {norm(t) for t in re.findall(r"[A-Za-z][A-Za-z0-9_]*", text)}
    squashed = squash(text)
    for name in funcs:
        key = norm(name)
        if key in skipped or "new" + key in skipped or not words.get(name):
            continue
        if key not in tokens and "new" + key not in tokens:
            fail(f"function {name} is not documented and not in 'Not in this language'")
        elif words[name] not in squashed:
            fail(f"function {name} has changed plain words")
    return errors


def page_list(root):
    names = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
    for pattern in ("docs/*.md", "docs/pages/*.md"):
        names += sorted(os.path.relpath(p, root) for p in glob.glob(os.path.join(root, pattern)))
    return [n for n in names if os.path.exists(os.path.join(root, n))]


def run(root):
    funcs = crate_functions(root)
    errors, words = check_functions_page(root, funcs)
    for rel in page_list(root):
        with open(os.path.join(root, rel), encoding="utf-8") as handle:
            text = handle.read()
        if MARKER in text.splitlines():
            errors += check_page(root, rel, text, funcs, words)
    return errors


def self_test():
    funcs_md = ("# t\n\n### foo_bar\n\n**In plain words:** Tells you foo.\n\n**Inputs:** x\n\n"
                "**Result:** y\n\n**It fails when:** z\n\n**Method:** m\n\n" + LANGUAGES_LINE
                + "\n\n" + FOOTER)
    good = ("# Page\n\n" + LANGUAGES_LINE + "\n\n### FooBar\n\n**In plain words:** Tells you foo.\n\n"
            "## Release notes\n\nNone.\n\n" + FOOTER)
    cases = {
        "good": (good, None),
        "no-function": (good.replace("FooBar", "Other"), "not documented"),
        "not-in-language": (good.replace("### FooBar", "Not in this language: FooBar"), None),
        "changed-words": (good.replace("Tells you foo", "Tells you bar"), "changed plain words"),
        "no-footer": (good.replace("justanyone.com", "example.com"), "footer"),
        "no-languages": (good.replace("**Languages:**", "**Tongues:**"), "Languages line"),
        "no-release-notes": (good.replace("## Release notes", "## News"), "Release notes"),
        "banned": (good.replace("None.", "See PLAN.md."), "banned text 'PLAN.md'"),
        "banned-in-technical-notes": (good.replace(FOOTER, "") + "## Technical notes\n\nPLAN.md\n\n" + FOOTER, None),
    }
    failed = []
    for label, (page, expect) in cases.items():
        with tempfile.TemporaryDirectory() as root:
            for rel, content in (("src/lib.rs", "pub use a::{FooBar, foo_bar};\n"),
                                 ("docs/pages/functions.md", funcs_md), ("docs/go.md", page)):
                os.makedirs(os.path.dirname(os.path.join(root, rel)), exist_ok=True)
                with open(os.path.join(root, rel), "w", encoding="utf-8") as handle:
                    handle.write(content)
            errors = run(root)
            ok = (not errors) if expect is None else any("docs/go.md" in e and expect in e for e in errors)
            if label == "banned-in-technical-notes":
                ok = not any("banned" in e for e in errors)
            if not ok:
                failed.append(f"{label}: {errors}")
    with tempfile.TemporaryDirectory() as root:
        os.makedirs(os.path.join(root, "src"))
        os.makedirs(os.path.join(root, "docs/pages"))
        with open(os.path.join(root, "docs/pages/functions.md"), "w", encoding="utf-8") as handle:
            handle.write("# t\n")
        with open(os.path.join(root, "src/lib.rs"), "w", encoding="utf-8") as handle:
            handle.write("pub use a::{foo_bar};\n")
        if not any("no '### foo_bar' header" in e for e in run(root)):
            failed.append("functions page without header was not found")
    for line in failed:
        print("self-test FAIL:", line)
    print("check_pages self-test:", "FAILED" if failed else "ok")
    return 1 if failed else 0


def main():
    if "--self-test" in sys.argv[1:]:
        return self_test()
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    errors = run(root)
    for error in errors:
        print("check_pages: ERROR:", error)
    print("check_pages:", "FAILED" if errors else "ok")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
