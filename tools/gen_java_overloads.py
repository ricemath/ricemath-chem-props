"""Add the Measured overloads to ChemProps.java (standard library only).

For each `<name>Propagate` method, the plain method `<name>(double ...)` gets a same-name overload
that takes one Measured per numeric input, in the plain order. The block between the two marker
lines is rewritten on every run, so the run is idempotent.
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PATH = ROOT / "java/src/main/java/com/ricemath/chemprops/ChemProps.java"
BEGIN = "  // BEGIN generated Measured overloads (tools/gen_java_overloads.py)\n"
EXACT = "the input; use {@link Measured#exact(double)} for an exact input"
END = "  // END generated Measured overloads\n"


def main() -> int:
    """Rewrite the generated block of ChemProps.java."""
    text = PATH.read_text()
    if BEGIN in text:
        head, rest = text.split(BEGIN, 1)
        tail = rest.split(END, 1)[1]
        text = head.rstrip() + "\n" + tail.lstrip("\n")
        text = text.rstrip() + "\n"
    names = re.findall(r"public static Propagated (\w+)Propagate\(", text)
    out = [BEGIN]
    for name in names:
        if name == "recordEval":
            params = [("ChempropsRecord", "record"), ("double", "t")]
        else:
            m = re.search(r"public static double " + name + r"\(([^)]*)\)", text)
            if not m:
                sys.stderr.write(f"no plain method for {name}\n")
                return 1
            params = [tuple(p.split()) for p in m.group(1).split(",")]
        sig, nums, docs = [], [], []
        for typ, pname in params:
            if typ == "double":
                sig.append(f"Measured {pname}")
                nums.append(pname)
                docs.append(f"   * @param {pname} {EXACT}")
            else:
                sig.append(f"{typ} {pname}")
                docs.append(f"   * @param {pname} the record")
        vals = ", ".join(f"{n}.value()" for n in nums)
        sds = ", ".join(f"{n}.stdDev()" for n in nums)
        call_prefix = "record, " if name == "recordEval" else ""
        out.extend(
            (
                "\n  /**\n",
                f"   * Works out {{@code {name}}} with standard deviations.\n   *\n",
                "\n".join(docs) + "\n",
                "   * @return the nominal value, standard deviation, gradient and warnings\n",
                "   * @throws ChempropsException when the C library rejects an input\n   */\n",
                f"  public static Propagated {name}({', '.join(sig)}) {{\n",
                f"    return {name}Propagate({call_prefix}\n",
                f"        new double[] {{{vals}}},\n",
                f"        new double[] {{{sds}}},\n",
                "        null);\n  }\n",
            )
        )
    out.append(END)
    body = "".join(out)
    idx = text.rstrip().rfind("}")
    text = text[:idx].rstrip() + "\n" + body + "}\n"
    PATH.write_text(text)
    sys.stdout.write(f"{len(names)} overloads\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
