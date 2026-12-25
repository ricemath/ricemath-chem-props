"""Write the Fortran measured-number module and its reference test.

Usage: python3 -I tools/gen_fortran_uncertain.py   (from the repository root)
Reads capi/include/ricemath_chemprops_uncertain.h and the templates in
tools/fortran_uncertain/. Writes fortran/src/ricemath_chemprops_uncertain.f90 and
fortran/test/uncertain_reference.f90. A function whose _u call has an input that is not
a measured number is skipped.
"""

import re
import sys
from itertools import starmap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_chemprops_uncertain.h"
TEMPLATES = ROOT / "tools/fortran_uncertain"
MODULE = ROOT / "fortran/src/ricemath_chemprops_uncertain.f90"
TEST = ROOT / "fortran/test/uncertain_reference.f90"
U_RE = re.compile(
    r"int32_t rm_chemprops_(\w+?)_u\(((?:rm_measured \w+, )+)"
    r"rm_measured_out \*out, RmChempropsErrorDetail \*detail\)"
)


def functions() -> list[tuple[str, list[str]]]:
    """Return (name, input names) for each scalar function of the header."""
    found = []
    for line in HEADER.read_text().splitlines():
        m = U_RE.match(line)
        if m and not m.group(1).endswith("_f32"):
            found.append((m.group(1), re.findall(r"rm_measured (\w+),", m.group(2))))
    return found


def fill(template: str, **values: str) -> str:
    """Replace each @KEY@ marker of a template."""
    for key, value in values.items():
        template = template.replace(f"@{key}@", value)
    return template


def read(name: str) -> str:
    """Return the text of a template file."""
    return (TEMPLATES / name).read_text()


def each(key: str, names: list[str]) -> list[str]:
    """Return one filled template for each function name."""
    return [fill(read(key).rstrip("\n"), NAME=n) for n in names]


def one_proc(name: str, args: list[str]) -> str:
    """Return the measured subroutine of one function."""
    return fill(
        read("proc.in").rstrip("\n"),
        NAME=name,
        ARGS=", ".join(args),
        DECLS="\n".join(f"    type(measured), intent(in) :: {a}" for a in args),
        N=str(len(args)),
        NAMES=", ".join(f"'{a}'" for a in args),
        XS=", ".join(f"{a}%value" for a in args),
        US=", ".join(f"{a}%std_dev" for a in args),
    )


def module_text(funcs: list[tuple[str, list[str]]]) -> str:
    """Return the text of the Fortran module."""
    names = [n for n, _ in funcs]
    uses = "  use ricemath_chemprops, &\n" + ", &\n".join(
        f"      & plain_{n} => {n}" for n in names
    )
    privates = "  private :: " + ", &\n      & ".join(f"plain_{n}, c_{n}, {n}_m" for n in names)
    return fill(
        read("module.in"),
        USES=uses,
        PRIVATES=privates,
        GENERICS="\n".join(each("generic.in", names)),
        CBINDS="\n".join(each("cbind.in", names)),
        PROCS="\n".join(starmap(one_proc, funcs)),
    )


def test_text(funcs: list[tuple[str, list[str]]]) -> str:
    """Return the text of the reference test program."""
    cases = []
    for name, args in funcs:
        count = len(args)
        cases.append(
            fill(
                read("case.in").rstrip("\n"),
                NAME=name,
                MS=", ".join(f"m({i + 1})" for i in range(count)),
                XS=", ".join(f"x({i + 1})" for i in range(count)),
            )
        )
    return fill(read("test.in"), CASES="\n".join(cases))


def main() -> None:
    """Write both files."""
    funcs = functions()
    MODULE.write_text(module_text(funcs))
    TEST.write_text(test_text(funcs))
    print(f"{len(funcs)} procedures", file=sys.stderr)


if __name__ == "__main__":
    main()
