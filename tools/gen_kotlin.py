"""Write the Kotlin wrapper, gap list and page table: python3 -I tools/gen_kotlin.py [--check]."""

import re
import sys
from pathlib import Path
from typing import NamedTuple

ROOT = Path(__file__).resolve().parent.parent
JAVA = "java/src/main/java/com/ricemath/chemprops/ChemProps.java"
HEADERS = ("capi/include/ricemath_chemprops.h", "capi/include/ricemath_chemprops_uncertain.h")
WRAPPER = "kotlin/src/main/kotlin/com/ricemath/chemprops/kotlin/ChemPropsK.kt"
GAPS = "kotlin/not-in-this-package.tsv"
PAGE = "kotlin/README.md"
FUNCTIONS = "docs/pages/functions.md"
BEGIN = "<!-- BEGIN generated: function table (tools/gen_kotlin.py) -->"
END = "<!-- END generated: function table -->"
KEYWORDS = {"as", "fun", "in", "is", "object", "typealias", "typeof", "val", "var", "when"}
TYPES = {
    "double": "Double",
    "float": "Float",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "Measured": "Measured",
    "String": "String",
    "ChempropsRecord": "ChempropsRecord",
    "boolean": "Boolean",
    "Propagated": "Propagated",
}
HEAD = """// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.
// Run `python3 -I tools/gen_kotlin.py` to write it again.
@file:JvmName("ChemPropsK")

package com.ricemath.chemprops.kotlin

import com.ricemath.chemprops.ChemProps
import com.ricemath.chemprops.ChempropsException
import com.ricemath.chemprops.ChempropsRecord
import com.ricemath.chemprops.Measured
import com.ricemath.chemprops.Propagated
"""


class Method(NamedTuple):
    """One public static method of the Java class."""

    name: str
    returns: str
    params: list[tuple[str, str]]
    doc: str


def read(rel: str) -> str:
    """Return the text of a file of the repository."""
    return (ROOT / rel).read_text(encoding="utf-8")


def parse_params(text: str) -> list[tuple[str, str]]:
    """Return (type, name) pairs of a Java parameter list."""
    pairs = []
    for part in text.split(","):
        words = part.split()
        if words:
            pairs.append((" ".join(words[:-1]), words[-1]))
    return pairs


def java_methods() -> list[Method]:
    """Return the public static methods of ChemProps with their Javadoc."""
    pattern = re.compile(
        r"/\*\*((?:(?!\*/).)*?)\*/\s*(?:@\w+(?:\([^)]*\))?\s*)*"
        r"public static ([\w<>\[\]]+) (\w+)\((.*?)\)\s*\{",
        re.DOTALL,
    )
    found = []
    for match in pattern.finditer(read(JAVA)):
        doc = "\n".join(re.sub(r"^\s*\* ?", "", ln) for ln in match.group(1).splitlines())
        found.append(Method(match.group(3), match.group(2), parse_params(match.group(4)), doc))
    return found


def kdoc_text(text: str) -> str:
    """Turn Javadoc markup into KDoc markup."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"\{@link #?(\w+)(?:\([^)]*\))?\}", r"[\1]", text)
    return re.sub(r"\{@link (\w+)#(\w+)(?:\([^)]*\))?\}", r"[\1.\2]", text)


def kdoc(doc: str) -> list[str]:
    """Return the KDoc lines of a Javadoc comment."""
    lines = ["/**"]
    for raw in kdoc_text(doc).strip().splitlines():
        line = raw.rstrip()
        lines.append(f" * {line}" if line else " *")
    lines.append(" */")
    return lines


def kt_name(name: str) -> str:
    """Return a Kotlin identifier."""
    return f"`{name}`" if name in KEYWORDS else name


def kt_params(method: Method) -> str:
    """Return the Kotlin parameter list of a method."""
    out = []
    for jtype, name in method.params:
        ktype = TYPES[jtype]
        if name == "r" and method.name.endswith("Propagate"):
            out.append(f"{name}: {ktype}? = null")
        else:
            out.append(f"{kt_name(name)}: {ktype}")
    return ", ".join(out)


def kt_return(method: Method) -> str:
    """Return the Kotlin result type and the conversion of the call."""
    if method.returns.startswith("Optional"):
        return "ChempropsRecord?"
    return TYPES[method.returns]


def kt_function(method: Method) -> list[str]:
    """Return the Kotlin source lines of one wrapper function."""
    args = ", ".join(kt_name(n) for _, n in method.params)
    call = f"ChemProps.{method.name}({args})"
    if method.returns.startswith("Optional"):
        call += ".orElse(null)"
    head = f"fun {method.name}({kt_params(method)}): {kt_return(method)} ="
    one = f"{head} {call}"
    body = [one] if len(one) <= 100 else [head, f"    {call}"]
    return [*kdoc(method.doc), *body, ""]


def wrapper_source(methods: list[Method]) -> str:
    """Return the text of the wrapper file."""
    lines = [HEAD]
    for method in methods:
        lines.extend(kt_function(method))
    return "\n".join(lines).rstrip("\n") + "\n"


def header_names() -> list[str]:
    """Return every function name of the C headers, in file order."""
    names = []
    pattern = re.compile(r"^(?:const char \*|int32_t )(rm_chemprops_\w+)\(", re.MULTILINE)
    for rel in HEADERS:
        names.extend(pattern.findall(read(rel)))
    return names


def camel(snake: str) -> str:
    """Return the lowerCamelCase form of a snake_case name."""
    head, *rest = snake.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in rest)


def has_float(method: Method) -> bool:
    """Tell if a method has a float input."""
    return any(t in ("float", "float[]") for t, _ in method.params)


def has_measured(method: Method) -> bool:
    """Tell if a method has a Measured input."""
    return any(t == "Measured" for t, _ in method.params)


def missing_reason(name: str) -> str:
    """Return the reason that no wrapper function covers the C name."""
    if name in ("rm_chemprops_error_kind", "rm_chemprops_error_kind_name"):
        return "a Kotlin program reads the kind from ChempropsException, not from a status code"
    if name.endswith(("_ratio", "_i64")):
        return "the forms of this language come with its own task"
    if name.endswith(("is_inchikey_f32", "parse_record_f32")):
        return "it has no float input, so it has no float form"
    return "the Java package has no method for it"


def covered(name: str, methods: list[Method]) -> str:
    """Return an empty text when a wrapper function covers the C name, else the reason."""
    base = name.removeprefix("rm_chemprops_")
    single = base.endswith("_f32")
    base = base.removesuffix("_f32")
    uncertain = base.endswith("_u")
    base = base.removesuffix("_u")
    java = camel(base)
    same = [m for m in methods if m.name == java]
    if uncertain:
        same = [m for m in same if has_measured(m)]
        if single:
            return "the Java package has one Measured form, with double numbers only"
    elif single:
        same = [m for m in same if has_float(m)]
        if base.endswith("_propagate"):
            return "the Java package has a propagate call with double arrays only"
    if same:
        return ""
    return missing_reason(name)


def gap_lines(methods: list[Method]) -> list[str]:
    """Return the lines of the gap list: function, tab, reason."""
    lines = []
    for name in header_names():
        reason = covered(name, methods)
        if reason:
            lines.append(f"{name}\t{reason}")
    return lines


def function_sections() -> dict[str, dict[str, str]]:
    """Map the normal name of each section of functions.md to its fields."""
    parts = re.split(r"^### +(.+)$", read(FUNCTIONS), flags=re.MULTILINE)
    out: dict[str, dict[str, str]] = {}
    for i in range(1, len(parts) - 1, 2):
        fields = {}
        for label in ("In plain words", "Inputs", "Result"):
            match = re.search(rf"\*\*{label}:\*\*(.*?)(?:\n\s*\n|$)", parts[i + 1], re.DOTALL)
            fields[label] = " ".join(match.group(1).split()) if match else ""
        for head in parts[i].split(","):
            word = head.strip().strip("`")
            if re.fullmatch(r"[a-z][a-z0-9_]*", word):
                out[word.replace("_", "")] = fields | {"name": word}
    return out


def cell(text: str) -> str:
    """Return text that is safe in a table cell."""
    return text.replace("|", "\\|") or "-"


def signature(method: Method) -> str:
    """Return the short Kotlin signature of a method for the table."""
    params = ", ".join(f"{n}: {TYPES[t]}" for t, n in method.params)
    return f"`{method.name}({params}): {kt_return(method)}`"


def table(methods: list[Method]) -> str:
    """Return the function table of the page, one line for each function."""
    sections = function_sections()
    groups: dict[str, list[Method]] = {}
    for method in methods:
        groups.setdefault(method.name, []).append(method)
    rows = [
        "| Function | Forms | In plain words | Inputs | Result |",
        "| --- | --- | --- | --- | --- |",
    ]
    for name, group in groups.items():
        info = sections.get(name.lower(), {})
        words = info.get("In plain words") or kdoc_text(group[0].doc).split("\n\n")[0]
        forms = "<br>".join(signature(m) for m in group)
        rows.append(
            f"| `{name}` | {forms} | {cell(' '.join(words.split()))} "
            f"| {cell(info.get('Inputs', ''))} | {cell(info.get('Result', ''))} |"
        )
    rows.append("")
    absent = [v["name"] for k, v in sections.items() if k not in {n.lower() for n in groups}]
    rows.append("Not in this language: " + ", ".join(absent) + ".")
    return "\n".join(rows)


def gap_table(lines: list[str]) -> str:
    """Return the list of the C functions that have no Kotlin function."""
    if not lines:
        return "Each C function has a Kotlin function."
    items = []
    for line in lines:
        name, reason = line.split("\t")
        items.append(f"- `{name}`: {reason}.")
    return "\n".join(items)


def page_source(methods: list[Method], gaps: list[str]) -> str:
    """Return the page with the generated parts written again."""
    text = read(PAGE)
    start = text.find(BEGIN)
    stop = text.find(END)
    if start < 0 or stop < start:
        message = f"{PAGE} has no pair of generated markers"
        raise SystemExit(message)
    inner = f"\n\n{table(methods)}\n\n### Functions without a Kotlin function\n\n"
    inner += gap_table(gaps) + "\n\n"
    return text[: start + len(BEGIN)] + inner + text[stop:]


def outputs() -> dict[str, str]:
    """Return the text of each generated file."""
    methods = java_methods()
    gaps = gap_lines(methods)
    return {
        WRAPPER: wrapper_source(methods),
        GAPS: "".join(f"{line}\n" for line in gaps),
        PAGE: page_source(methods, gaps),
    }


def main() -> int:
    """Write the files, or with --check compare them."""
    wanted = outputs()
    if "--check" in sys.argv[1:]:
        stale = [rel for rel, text in wanted.items() if read_or_empty(rel) != text]
        for rel in stale:
            print(f"gen_kotlin: {rel} differs; run python3 -I tools/gen_kotlin.py", file=sys.stderr)
        return 1 if stale else 0
    for rel, text in wanted.items():
        path = ROOT / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


def read_or_empty(rel: str) -> str:
    """Return the text of a file, or an empty text when it is absent."""
    path = ROOT / rel
    return path.read_text(encoding="utf-8") if path.exists() else ""


if __name__ == "__main__":
    sys.exit(main())
