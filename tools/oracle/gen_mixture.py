"""Reference values for the mixture rules (src/mixture.rs).

Run: python3 -I tools/oracle/gen_mixture.py.

Standard library and mpmath only. It shares no code with the crate. The Kay averages and the
Lorentz rule use exact rational arithmetic on the binary values of the inputs; the Berthelot
rule uses mpmath at 60 digits. Inputs are invented test values, not property data.
Output: tests/data/mixture.tsv; columns: name, first input, second input, third input, expected.
"""

import pathlib
import sys
from fractions import Fraction

import mpmath

mpmath.mp.dps = 60
OUT = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "mixture.tsv"
X = [[0.25, 0.75], [0.5, 0.25, 0.25], [1.0, 0.0, 0.0], [0.125, 0.375, 0.25, 0.25]]
TC = [400.0, 520.0, 610.0, 330.0]
PC = [4.0e6, 3.1e6, 5.5e6, 2.2e6]
OMEGA = [0.1, 0.3, -0.05, 0.22]


def fl(v: list[float]) -> str:
    """Space-separated floats."""
    return " ".join(repr(float(a)) for a in v)


def main() -> int:
    """Write the reference file."""
    lines = [
        "# generator: tools/oracle/gen_mixture.py; mpmath " + mpmath.__version__,
        "# columns: name, x or first input, second input, third input (or -), expected",
    ]
    for name, prop in [("kay_tc", TC), ("kay_pc", PC), ("kay_omega", OMEGA)]:
        for x in X:
            v = prop[: len(x)]
            exact = sum((Fraction(a) * Fraction(b) for a, b in zip(x, v, strict=True)), Fraction(0))
            lines.append("\t".join([name, fl(x), fl(v), "-", repr(float(exact))]))
    for si, sj in [(3.0, 4.0), (2.5, 3.7), (1e-10, 3e-10)]:
        mean = float((Fraction(si) + Fraction(sj)) / 2)
        lines.append("\t".join(["lorentz_sigma", repr(si), repr(sj), "-", repr(mean)]))
    pairs = [(100.0, 400.0, 0.0), (120.0, 90.0, 0.05), (250.0, 31.0, -0.1), (0.0, 5.0, 0.2)]
    for ei, ej, k in pairs:
        e = (1 - mpmath.mpf(k)) * mpmath.sqrt(mpmath.mpf(ei) * mpmath.mpf(ej))
        lines.append("\t".join(["berthelot_epsilon", repr(ei), repr(ej), repr(k), repr(float(e))]))
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
