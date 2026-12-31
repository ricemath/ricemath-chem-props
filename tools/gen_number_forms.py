"""Check and join the per-module number-form manifests.

The generator writes f32 and ratio wrappers from rows in docs/number-forms.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
HEAD = "function\tf64\tf32\tuncertain\tratio\tinteger\tformula\texample\treason\n"


def modules() -> list[str]:
    """Return source modules with public functions, excluding support modules."""
    found = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        if path.stem in {"lib", "number"} or "generated" in path.parts:
            continue
        text = path.read_text(encoding="utf-8").split("#[cfg(test)]", 1)[0]
        if re.search(r"^pub (?:const )?fn ", text, re.MULTILINE):
            found.append(path.relative_to(ROOT / "src").with_suffix("").as_posix())
    return found


def joined(listed: list[str]) -> str:
    """Return the joined module list."""
    out = "module\t" + HEAD
    for module in listed:
        path = LISTS / f"{module}.tsv"
        if path.is_file():
            out += "".join(
                f"{module}\t{x}\n" for x in path.read_text(encoding="utf-8").splitlines()[1:]
            )
    return out


def check() -> None:
    """Check that joined list, when present, reflects module lists."""
    listed = (
        sorted(p.relative_to(LISTS).with_suffix("").as_posix() for p in LISTS.rglob("*.tsv"))
        if LISTS.is_dir()
        else []
    )
    missing = [module for module in modules() if module not in listed]
    if "--complete" in sys.argv and missing:
        raise SystemExit(
            "\n".join(f"{module}: no docs/number-forms/{module}.tsv" for module in missing)
        )
    if JOINED.is_file():
        names = {
            line.split("\t", 1)[0] for line in JOINED.read_text(encoding="utf-8").splitlines()[1:]
        }
        expected = joined([module for module in listed if module in names])
        if JOINED.read_text(encoding="utf-8") != expected:
            message = "docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join"
            raise SystemExit(message)
    print(f"number forms: ok, {len(listed)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run the requested command."""
    args = sys.argv[1:]
    if args in (["--check"], ["--check", "--complete"]):
        check()
    elif args == ["--join"]:
        JOINED.write_text(
            joined(
                sorted(
                    p.relative_to(LISTS).with_suffix("").as_posix() for p in LISTS.rglob("*.tsv")
                )
            ),
            encoding="utf-8",
        )
    elif args[:1] == ["--write"] and len(args) > 1:
        message = "number forms: module generation requires a reviewed list row"
        raise SystemExit(message)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
