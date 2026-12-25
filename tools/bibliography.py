"""Register of the sources and methods of the public functions (standard library only).

python3 -I tools/bibliography.py --check    fail when the register or a written file is wrong
python3 -I tools/bibliography.py --write    write works.bib, the bibliography page, the README line
python3 -I tools/bibliography.py --root DIR ...   use another tree (the tests use a small sample)

The form of the files is in docs/bibliography/README.md.
"""

from __future__ import annotations

import argparse
import re
import sys
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = ("none", "via", "direct")
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READ_WORDS = {
    "none": "nobody on this project has read it",
    "via": "known through another work that was read",
    "direct": "read by the author of the spec",
}
BIB_TYPES = {"paper": "article", "book": "book", "report": "techreport"}
MARK = ("<!-- bibliography:start -->", "<!-- bibliography:end -->")
PUB_FN = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
HEAD = re.compile(r"^(?:impl(?:<[^>]*>)?\s+(?:\w+::)*(\w+)|pub mod (\w+))")


def public_functions(root: Path) -> dict[str, str]:
    """Return {name: module} for each public function of src/; a method is `Type::method`."""
    found: dict[str, str] = {}
    for path in sorted((root / "src").glob("*.rs")):
        owner = None
        for line in path.read_text(encoding="utf-8").splitlines():
            head = HEAD.match(line)
            if head:
                owner = head.group(1)
            elif line[:1] not in {" ", "}", "", "\t"}:
                owner = None
            fn = PUB_FN.match(line)
            if fn:
                name = f"{owner}::{fn.group(2)}" if owner and fn.group(1) else fn.group(2)
                found[name] = path.stem
    return found


def slug(heading: str) -> str:
    """Return the anchor of a heading, as GitHub makes it."""
    text = heading.strip().lower().replace(" ", "-")
    return re.sub(r"[^\w-]", "", text)


def headings(path: Path) -> set[str]:
    """Return the anchors of the headings of a Markdown file."""
    if not path.is_file():
        return set()
    return {
        slug(m.group(1))
        for m in re.finditer(r"^#{1,6}\s+(.+?)\s*$", path.read_text(encoding="utf-8"), re.MULTILINE)
    }


def read_pairs(path: Path) -> dict[str, str]:
    """Read `name<TAB>reason` lines (the reason may be empty)."""
    out: dict[str, str] = {}
    if path.is_file():
        for raw in path.read_text(encoding="utf-8").splitlines():
            if raw.strip():
                name, _, reason = raw.partition("\t")
                out[name.strip()] = reason.strip()
    return out


class Register:
    """The register of one tree."""

    def __init__(self, root: Path) -> None:
        """Load the files of the tree at `root`."""
        self.root = root
        bib = root / "docs" / "bibliography"
        self.works = (
            tomllib.loads((bib / "works.toml").read_text(encoding="utf-8"))
            if (bib / "works.toml").is_file()
            else {}
        )
        self.funcs = (
            tomllib.loads((bib / "functions.toml").read_text(encoding="utf-8"))
            if (bib / "functions.toml").is_file()
            else {}
        )
        self.gaps = read_pairs(root / "docs" / "missing-citations.txt")
        self.first = read_pairs(bib / "first-gaps.txt")
        self.public = public_functions(root)
        self.errors: list[str] = []

    def entry(self, name: str) -> dict | None:
        """Return the entry of a function, or its `Type::*` entry."""
        if name in self.funcs:
            return self.funcs[name]
        if "::" in name:
            return self.funcs.get(name.split("::", 1)[0] + "::*")
        return None

    def method_ok(self, entry: dict) -> bool:
        """Return True when the method link names an existing heading."""
        doc, _, anchor = str(entry.get("method", "")).partition("#")
        return doc.startswith("docs/methods/") and anchor in headings(self.root / doc)

    def complete(self, name: str, seen: frozenset[str] = frozenset()) -> bool:
        """Apply the completeness rule of docs/bibliography/README.md."""
        entry = self.entry(name)
        if entry is None or name in seen:
            return False
        kind = entry.get("kind")
        if kind == "same-as":
            return self.complete(str(entry.get("of", "")), seen | {name})
        if kind in {"definition", "derived"}:
            return self.method_ok(entry)
        return any(
            r.get("read") in {"direct", "via"}
            and r.get("locator", "missing") not in {"", "missing"}
            for r in entry.get("refs", [])
        )

    def check_entries(self) -> None:
        """Rules for each entry of functions.toml."""
        err = self.errors.append
        for name, entry in self.funcs.items():
            base = name.split("::")[0]
            exists = name in self.public or (
                name.endswith("::*") and any(p.startswith(base + "::") for p in self.public)
            )
            if not exists:
                err(f"{name}: no such public function in src/; remove the entry")
            kind = entry.get("kind")
            if kind not in KINDS:
                err(f"{name}: kind must be one of {sorted(KINDS)}")
            if kind == "same-as":
                if entry.get("of") not in self.public:
                    err(f"{name}: same-as needs `of` = a public function of src/")
                continue
            if not self.method_ok(entry):
                err(f"{name}: write the `method` section in docs/methods/ (file or heading)")
            for ref in entry.get("refs", []):
                self.check_ref(name, ref)

    def check_ref(self, name: str, ref: dict) -> None:
        """Rules for one ref."""
        err = self.errors.append
        if ref.get("work") not in self.works:
            err(f"{name}: ref names no work: add [{ref.get('work')}] to works.toml")
        read = ref.get("read")
        if read not in READS:
            err(f"{name}: read must be direct, via or none")
        if ref.get("role") not in ROLES:
            err(f"{name}: role must be one of {sorted(ROLES)}")
        if read == "via" and ref.get("via") not in self.works:
            err(f"{name}: read = via needs `via` = the key of the work that was read")
        if read in {"direct", "via"} and ref.get("locator", "missing") in {"", "missing"}:
            err(f"{name}: a {read} ref needs a locator that was read (else read = none)")

    def check_gaps(self) -> None:
        """Rules for the gap lists and for the coverage."""
        err = self.errors.append
        for name in self.public:
            done = self.complete(name)
            if name not in self.gaps and not done:
                err(
                    f"{name}: add a complete entry, or `{name}<TAB>reason` in missing-citations.txt"
                )
        for name, reason in self.gaps.items():
            if name not in self.public:
                err(f"{name}: gap name does not exist in src/; remove the line")
            elif self.complete(name):
                err(f"{name}: the function is complete; remove it from docs/missing-citations.txt")
            if name not in self.first:
                err(f"{name}: not in docs/bibliography/first-gaps.txt; a gap may not be new")
            if not reason:
                err(f"{name}: write the reason after the tab")
        for name in self.first:
            if name not in self.public:
                err(f"{name}: in first-gaps.txt but not in src/; remove the line")

    def check_specs(self) -> None:
        """Reject a spec citation with `work:` that says more than the register."""
        best: dict[str, int] = {}
        for entry in self.funcs.values():
            for ref in entry.get("refs", []):
                key = ref.get("work")
                best[key] = max(
                    best.get(key, 0),
                    READS.index(ref.get("read", "none")) if ref.get("read") in READS else 0,
                )
        for spec in sorted((self.root / "spec").glob("*.yaml")):
            text = spec.read_text(encoding="utf-8")
            for work, read in re.findall(
                r"^\s+work:\s*(\S+)\s*\n(?:\s+\w+:.*\n)*?\s+read:\s*(\S+)", text, re.MULTILINE
            ):
                if work not in self.works:
                    self.errors.append(f"{spec.name}: citation names no work {work}")
                elif read in READS and READS.index(read) > best.get(work, 0):
                    self.errors.append(
                        f"{spec.name}: read {read} for {work} says more than the register"
                    )

    def users(self) -> dict[str, list[tuple[str, str]]]:
        """{work: [(function, read)]} in sorted order."""
        out: dict[str, list[tuple[str, str]]] = {k: [] for k in self.works}
        for name in sorted(self.funcs):
            for ref in self.funcs[name].get("refs", []):
                out.setdefault(ref.get("work"), []).append((name, ref.get("read", "none")))
        return out

    def render_bib(self) -> str:
        """Return the text of works.bib."""
        parts = []
        for key in sorted(self.works):
            w = self.works[key]
            fields = [
                ("author", " and ".join(w.get("authors", []))),
                ("title", w.get("title")),
                ("year", w.get("year")),
                ("journal" if w.get("kind") == "paper" else "howpublished", w.get("container")),
                ("volume", w.get("volume")),
                ("number", w.get("issue")),
                ("pages", w.get("pages")),
                ("publisher", w.get("publisher")),
                ("edition", w.get("edition")),
                ("doi", w.get("doi")),
                ("url", w.get("url")),
            ]
            body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields if v not in {None, ""})
            parts.append(f"@{BIB_TYPES.get(w.get('kind'), 'misc')}{{{key},\n{body}\n}}\n")
        return "\n".join(parts)

    def counts(self) -> tuple[int, int]:
        """(complete functions, public functions)."""
        return sum(1 for n in self.public if self.complete(n)), len(self.public)

    def render_page(self) -> str:
        """Return the text of docs/pages/bibliography.md."""
        done, total = self.counts()
        lines = [
            "# Bibliography",
            "",
            (
                f"{done} of {total} public functions have a complete entry. "
                "The others are in `docs/missing-citations.txt` with the reason."
            ),
            "",
        ]
        users = self.users()
        for key in sorted(self.works):
            w = self.works[key]
            head = (
                f"{'; '.join(w.get('authors', []))} ({w.get('year', 'no year')}), {w.get('title')}"
            )
            place = ", ".join(
                str(w[k])
                for k in ("container", "volume", "issue", "pages", "publisher")
                if w.get(k)
            )
            lines += [f"## {key}", "", head + (f". {place}." if place else "."), ""]
            if w.get("doi"):
                lines += [f"DOI: <https://doi.org/{w['doi']}>", ""]
            lines += [
                (
                    f"Publication data checked: {w.get('checked', 'no')}. "
                    "This proves the data, not that the work was read."
                ),
                "",
            ]
            if users[key]:
                lines.append("Functions that use it:")
                lines += [f"- `{fn}`: {READ_WORDS.get(read, read)}" for fn, read in users[key]]
            else:
                lines.append("No function uses it yet.")
            lines.append("")
        return "\n".join(lines)

    def render_readme(self) -> str:
        """Return the marked README block."""
        done, total = self.counts()
        text = (
            f"Sources: {done} of {total} public functions show a complete source and method; "
            "the rest are listed with a reason. See [the bibliography](docs/pages/bibliography.md)."
        )
        return f"{MARK[0]}\n{text}\n{MARK[1]}"

    def outputs(self) -> dict[str, str]:
        """{path: text} of each written file."""
        out = {
            "docs/bibliography/works.bib": self.render_bib(),
            "docs/pages/bibliography.md": self.render_page(),
        }
        readme = self.root / "README.md"
        if readme.is_file():
            text = readme.read_text(encoding="utf-8")
            block = self.render_readme()
            if MARK[0] in text and MARK[1] in text:
                pre, _, rest = text.partition(MARK[0])
                post = rest.partition(MARK[1])[2]
                out["README.md"] = pre + block + post
            else:
                cut = text.rfind("\n---\n")
                if cut >= 0:
                    out["README.md"] = text[:cut].rstrip("\n") + "\n\n" + block + "\n" + text[cut:]
                else:
                    out["README.md"] = text.rstrip("\n") + "\n\n" + block + "\n"
        return out

    def check_written(self) -> None:
        """Each written file must be what --write gives."""
        for rel, text in self.outputs().items():
            path = self.root / rel
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                self.errors.append(
                    f"{rel}: differs from the generated text; run tools/bibliography.py --write"
                )


def main(argv: list[str]) -> int:
    """Run the tool; return the exit code."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--write", action="store_true")
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    args = parser.parse_args(argv)
    if args.check == args.write:
        parser.error("give exactly one of --check and --write")
    reg = Register(Path(args.root))
    if args.write:
        for rel, text in reg.outputs().items():
            (reg.root / rel).parent.mkdir(parents=True, exist_ok=True)
            (reg.root / rel).write_text(text, encoding="utf-8")
        print(f"bibliography: wrote {len(reg.outputs())} files")
        return 0
    reg.check_entries()
    reg.check_gaps()
    reg.check_specs()
    reg.check_written()
    for e in reg.errors:
        print(f"bibliography: {e}", file=sys.stderr)
    if reg.errors:
        return 1
    done, total = reg.counts()
    print(f"bibliography: {done} of {total} public functions complete, {len(reg.gaps)} gaps")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
