#!/usr/bin/env python3
"""Add the Measured overloads to ChemProps.java (standard library only).

For each `<name>Propagate` method, the plain method `<name>(double ...)` gets a same-name overload
that takes one Measured per numeric input, in the plain order. The block between the two marker
lines is rewritten on every run, so the run is idempotent.
"""
import re
import sys
from pathlib import Path

PATH = Path(__file__).resolve().parent.parent / "java/src/main/java/com/ricemath/chemprops/ChemProps.java"
BEGIN = "  // BEGIN generated Measured overloads (tools/gen_java_overloads.py)\n"
END = "  // END generated Measured overloads\n"


def main() -> int:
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
                print("no plain method for", name, file=sys.stderr)
                return 1
            params = [tuple(p.split()) for p in m.group(1).split(",")]
        sig, nums, docs = [], [], []
        for typ, pname in params:
            if typ == "double":
                sig.append(f"Measured {pname}")
                nums.append(pname)
                docs.append(f"   * @param {pname} the input and its standard deviation; use {{@link Measured#exact(double)}} for an exact input")
            else:
                sig.append(f"{typ} {pname}")
                docs.append(f"   * @param {pname} the record")
        vals = ", ".join(f"{n}.value()" for n in nums)
        sds = ", ".join(f"{n}.stdDev()" for n in nums)
        call_prefix = "record, " if name == "recordEval" else ""
        out.append("\n  /**\n")
        out.append(f"   * Works out {{@code {name}}} with standard deviations, for independent inputs.\n   *\n")
        out.append("\n".join(docs) + "\n")
        out.append("   * @return the nominal value, standard deviation, gradient and warnings\n")
        out.append("   * @throws ChempropsException when the C library rejects an input\n   */\n")
        out.append(f"  public static Propagated {name}({', '.join(sig)}) {{\n")
        out.append(f"    return {name}Propagate({call_prefix}new double[] {{{vals}}}, new double[] {{{sds}}}, null);\n  }}\n")
    out.append(END)
    body = "".join(out)
    idx = text.rstrip().rfind("}")
    text = text[:idx].rstrip() + "\n" + body + "}\n"
    PATH.write_text(text)
    print(len(names), "overloads")
    return 0


if __name__ == "__main__":
    sys.exit(main())
