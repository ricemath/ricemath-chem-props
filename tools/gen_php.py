"""Generate the PHP declarations, the wrapper class and the function table of the page."""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("capi/include/ricemath_chemprops.h", "capi/include/ricemath_chemprops_uncertain.h")
PREFIX = "rm_chemprops_"
BEGIN = "<!-- functions:begin -->"
END = "<!-- functions:end -->"
BANNER = "DO NOT EDIT: made by python3 -I tools/gen_php.py"
FIXED = (
    ("dippr_102", 4),
    ("dippr_105", 4),
    ("dippr_", 5),
    ("nasa7_", 7),
    ("nasa9_", 9),
    ("shomate_", 8),
    ("wagner", 4),
    ("joback_cp", 4),
    ("joback_viscosity", 2),
)
PROTO = re.compile(
    r"^(const char \*|int32_t )(rm_chemprops_\w+)\((.*)\);\s*/\*\s*(.*?)\s*\*/\s*$",
)
PARAM = re.compile(r"^(?:const\s+)?(\w+)\s*(\*?)\s*(\w+)$")


@dataclass(frozen=True)
class Param:
    """One parameter of a C function."""

    ctype: str
    pointer: bool
    name: str


@dataclass(frozen=True)
class Func:
    """One C function of a header."""

    name: str
    returns_text: bool
    params: tuple[Param, ...]
    doc: str

    @property
    def base(self) -> str:
        """Return the name without the prefix."""
        return self.name[len(PREFIX) :]


def camel(snake: str) -> str:
    """Return lowerCamelCase for a snake_case name."""
    parts = snake.split("_")
    return parts[0] + "".join(p.capitalize() for p in parts[1:])


def read_functions(root: Path) -> list[Func]:
    """Read every function of both headers, in file order."""
    funcs: list[Func] = []
    for rel in HEADERS:
        for line in (root / rel).read_text(encoding="utf-8").splitlines():
            match = PROTO.match(line)
            if not match or match.group(2).endswith(("_ratio", "_i64")):
                # The exact-number forms of this language come with its own task.
                continue
            params = []
            if match.group(3) != "void":
                for raw in match.group(3).split(","):
                    got = PARAM.match(raw.strip())
                    if not got:
                        message = f"cannot read parameter {raw!r}"
                        raise ValueError(message)
                    params.append(Param(got.group(1), bool(got.group(2)), got.group(3)))
            funcs.append(
                Func(match.group(2), "char" in match.group(1), tuple(params), match.group(4))
            )
    return funcs


def declarations(root: Path) -> str:
    """Return the C declarations of both headers: no preprocessor line, each type once."""
    seen: list[str] = []
    for rel in HEADERS:
        text = re.sub(r"/\*.*?\*/", "", (root / rel).read_text(encoding="utf-8"), flags=re.DOTALL)
        lines = [
            ln
            for ln in text.splitlines()
            if not ln.lstrip().startswith("#") and ln.strip() not in ('extern "C" {', "}")
        ]
        for stmt in re.findall(r"[^;{}]*\{[^}]*\}[^;]*;|[^;{}]+;", "\n".join(lines)):
            flat = " ".join(stmt.split())
            if flat and flat not in seen:
                seen.append(flat)
    return "\n".join(seen) + "\n"


def fixed_length(base: str) -> int:
    """Return the number of values that a fixed array needs."""
    for prefix, size in FIXED:
        if base.startswith(prefix):
            return size
    message = f"no fixed length for {base}"
    raise ValueError(message)


def scalar_type(ctype: str) -> str:
    """Return the C scalar type of a float family."""
    return "float" if ctype.endswith("f32") or ctype == "float" else "double"


@dataclass
class Body:
    """The pieces of one wrapper."""

    sig: list[str]
    prep: list[str]
    args: list[str]


def add_input(func: Func, index: int, body: Body) -> None:
    """Add the PHP parameter, the set-up lines and the C arguments of one input."""
    p = func.params[index]
    var = camel(p.name)
    nxt = func.params[index + 1] if index + 1 < len(func.params) else None
    has_len = nxt is not None and nxt.ctype == "size_t"
    if p.ctype == "char":
        body.sig.append(f"string ${var}")
        body.args.append(f"${var}, strlen(${var})")
    elif p.ctype == "RmChempropsRecord":
        body.sig.append(f"Record ${var}")
        body.prep.append(f"${var}C = Native::record($ffi, ${var});")
        body.args.append(f"${var}C")
    elif p.ctype.startswith("rm_measured"):
        body.sig.append(f"Measured ${var}")
        body.prep.append(f"${var}C = Native::measured($ffi, '{p.ctype}', ${var});")
        body.args.append(f"${var}C")
    elif p.pointer:
        add_array(func, p, body, has_len=has_len)
    else:
        body.sig.append(f"float ${var}")
        body.args.append(f"${var}")


def add_array(func: Func, p: Param, body: Body, *, has_len: bool) -> None:
    """Add an array input: a list with a length argument, or a fixed or propagate array."""
    var = camel(p.name)
    ctype = scalar_type(p.ctype)
    if "propagate" in func.base and p.name in ("x", "u", "r"):
        count = str(value_count(func))
        if p.name == "r":
            body.sig.append(f"?array ${var} = null")
            size = f"{count} * {count}"
            body.prep.append(
                f"${var}C = ${var} === null ? null"
                f" : Native::array($ffi, '{ctype}', ${var}, {size}, '{var}');"
            )
        else:
            body.sig.append(f"array ${var}")
            body.prep.append(f"${var}C = Native::array($ffi, '{ctype}', ${var}, {count}, '{var}');")
        body.args.append(f"${var}C")
        return
    body.sig.append(f"array ${var}")
    if has_len:
        body.prep.append(f"${var}C = Native::array($ffi, '{ctype}', ${var}, null, '{var}');")
        body.args.append(f"${var}C, count(${var})")
    else:
        size = fixed_length(func.base)
        body.prep.append(f"${var}C = Native::array($ffi, '{ctype}', ${var}, {size}, '{var}');")
        body.args.append(f"${var}C")


def value_count(func: Func) -> int:
    """Return the number of input values of a propagate call, read from its comment."""
    match = re.search(r"(\d+) values?", func.doc)
    if not match:
        message = f"no value count in the comment of {func.name}"
        raise ValueError(message)
    return int(match.group(1))


def method(func: Func) -> str:
    """Return the PHP source of one wrapper method."""
    name = camel(func.base)
    doc = func.doc.replace("*/", "* /")
    if func.returns_text or not any(p.name == "detail" for p in func.params):
        return text_method(func, name, doc)
    body = Body([], [], [])
    outs = [p for p in func.params if p.name in ("out", "gradient")]
    skip = {"out", "gradient", "detail"}
    for index, p in enumerate(func.params):
        if p.name not in skip and p.ctype != "size_t":
            add_input(func, index, body)
    kind = next(p for p in outs if p.name == "out").ctype
    ret, make, fetch = output(kind, func)
    lines = [
        f"    /** {doc} */",
        f"    public static function {name}({', '.join(body.sig)}): {ret}",
        "    {",
    ]
    lines.append("        $ffi = Native::ffi();")
    lines += [f"        {ln}" for ln in body.prep]
    lines.append(f"        $out = $ffi->new('{make}[1]');")
    call = [*body.args, "$out"]
    if any(p.name == "gradient" for p in outs):
        grad = scalar_type(kind)
        lines.append(f"        $gradient = $ffi->new('{grad}[{value_count(func)}]');")
        call.append("$gradient")
    lines.extend(
        (
            "        $detail = $ffi->new('RmChempropsErrorDetail[1]');",
            f"        Native::check($ffi->{func.name}({', '.join([*call, '$detail'])}), $detail);",
            f"        return {fetch};",
        )
    )
    return "\n".join([*lines, "    }"])


def output(kind: str, func: Func) -> tuple[str, str, str]:
    """Return the PHP result type, the C type of the out array and the return expression."""
    grad = any(p.name == "gradient" for p in func.params)
    if kind.startswith("rm_measured_out"):
        fetch = "Native::measuredOut($out[0])"
        if grad:
            return "Propagated", kind, f"new Propagated({fetch}, Native::list($gradient))"
        return "MeasuredResult", kind, fetch
    if kind == "RmChempropsRecord":
        return "?Record", kind, "Native::recordOut($out[0])"
    if kind == "int32_t":
        return "bool", kind, "$out[0] !== 0"
    return "float", scalar_type(kind), "$out[0]"


def text_method(func: Func, name: str, doc: str) -> str:
    """Return the PHP source of a function without error detail."""
    sig = ", ".join(f"int ${camel(p.name)}" for p in func.params)
    args = ", ".join(f"${camel(p.name)}" for p in func.params)
    if func.returns_text:
        ret, expr = "string", f"(string) $ffi->{func.name}({args})"
    else:
        ret, expr = "int", f"$ffi->{func.name}({args})"
    return "\n".join(
        [
            f"    /** {doc} */",
            f"    public static function {name}({sig}): {ret}",
            "    {",
            "        $ffi = Native::ffi();",
            f"        return {expr};",
            "    }",
        ]
    )


def wrapper_class(funcs: list[Func]) -> str:
    """Return the source of the generated wrapper class."""
    head = [
        "<?php",
        "",
        f"// {BANNER}",
        "// Source: the two C headers of the capi folder.",
        "declare(strict_types=1);",
        "",
        "namespace RiceMath\\ChemProps;",
        "",
        "/** The functions of the C library. */",
        "final class ChemProps",
        "{",
    ]
    return "\n".join([*head, "\n\n".join(method(f) for f in funcs), "}", ""])


def sections(text: str) -> dict[str, str]:
    """Map each name in a header of functions.md to the body of its section."""
    parts = re.split(r"^### +(.+)$", text, flags=re.MULTILINE)
    out: dict[str, str] = {}
    for i in range(1, len(parts) - 1, 2):
        for raw in parts[i].split(","):
            out[raw.strip().strip("`")] = parts[i + 1]
    return out


def field(body: str, label: str) -> str:
    """Return one labelled paragraph of a section, on one line."""
    match = re.search(rf"\*\*{label}:\*\*(.*?)(?:\n\s*\n|$)", body, re.DOTALL)
    return " ".join(match.group(1).split()) if match else ""


def group_key(base: str) -> str:
    """Return the name that a function and its f32 form share."""
    return base.removesuffix("_f32")


def cell(text: str) -> str:
    """Return text that is safe inside a table cell."""
    return text.replace("|", "\\|")


def table(root: Path, funcs: list[Func]) -> str:
    """Return the function table of the page, one line for each function."""
    path = root / "docs/pages/functions.md"
    docs = sections(path.read_text(encoding="utf-8")) if path.exists() else {}
    groups: dict[str, list[str]] = {}
    firsts: dict[str, Func] = {}
    for func in funcs:
        key = group_key(func.base)
        groups.setdefault(key, []).append(f"`{camel(func.base)}`")
        firsts.setdefault(key, func)
    rows = [
        "| PHP methods | What it does | Inputs, with units | Result, with unit |",
        "|---|---|---|---|",
    ]
    for key, names in groups.items():
        body = docs.get(key, "")
        first = firsts[key]
        plain = field(body, "In plain words") or first.doc
        inputs = field(body, "Inputs") or ", ".join(p.name for p in first.params[:-1]) or "none"
        result = field(body, "Result") or first.doc
        rows.append(f"| {', '.join(names)} | {cell(plain)} | {cell(inputs)} | {cell(result)} |")
    return "\n".join(rows)


def page_text(root: Path, funcs: list[Func]) -> str:
    """Return the page with the function table between the markers."""
    page = (root / "php/README.md").read_text(encoding="utf-8")
    start, end = page.find(BEGIN), page.find(END)
    if start < 0 or end < start:
        message = "php/README.md has no marker comments for the function table"
        raise ValueError(message)
    return page[: start + len(BEGIN)] + "\n" + table(root, funcs) + "\n" + page[end:]


def outputs(root: Path) -> dict[str, str]:
    """Return the text of each generated file, by path under root."""
    funcs = read_functions(root)
    return {
        "php/src/declarations.h": f"/* {BANNER} */\n" + declarations(root),
        "php/src/ChemProps.php": wrapper_class(funcs),
        "php/README.md": page_text(root, funcs),
    }


def main() -> int:
    """Write the generated files, or check them with --check."""
    check = "--check" in sys.argv[1:]
    bad = 0
    for rel, text in outputs(ROOT).items():
        path = ROOT / rel
        if check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                print(f"gen_php: {rel} is not up to date; run python3 -I tools/gen_php.py")
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
