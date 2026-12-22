"""Reference values for the inverse functions (src/inverse.rs).

Run: python3 -I tools/oracle/gen_inverse.py.

Standard library and mpmath only. It shares no code with the crate. For each case the generator
picks a temperature, evaluates the forward form at 60 digits and writes the value; the crate must
find the temperature again. The coefficients are invented test inputs, not property data.
Output: tests/data/inverse.tsv, columns: name, params, t, y, t_lo, t_hi.
"""

import pathlib
import sys
from collections.abc import Callable, Sequence

import mpmath

mpmath.mp.dps = 60
mp = mpmath.mp
Form = Callable[[Sequence[float], mpmath.mpf], mpmath.mpf]
OUT = pathlib.Path(__file__).resolve().parent.parent.parent / "tests" / "data" / "inverse.tsv"


def wagner(e3: mpmath.mpf, e4: mpmath.mpf) -> Form:
    """Return the Wagner pressure in the form with the exponents e3 and e4."""

    def f(p: Sequence[float], t: mpmath.mpf) -> mpmath.mpf:
        a, b, c, d, tc, pc = (mp.mpf(v) for v in p)
        tau = 1 - t / tc
        s = a * tau + b * tau ** mp.mpf("1.5") + c * tau**e3 + d * tau**e4
        return pc * mp.exp(tc / t * s)

    return f


def d100(p: Sequence[float], t: mpmath.mpf) -> mpmath.mpf:
    """DIPPR 100."""
    a, b, c, d, e = (mp.mpf(v) for v in p)
    return a + b * t + c * t**2 + d * t**3 + e * t**4


def d101(p: Sequence[float], t: mpmath.mpf) -> mpmath.mpf:
    """DIPPR 101."""
    a, b, c, d, e = (mp.mpf(v) for v in p)
    return mp.exp(a + b / t + c * mp.log(t) + d * t**e)


def d102(p: Sequence[float], t: mpmath.mpf) -> mpmath.mpf:
    """DIPPR 102."""
    a, b, c, d = (mp.mpf(v) for v in p)
    return a * t**b / (1 + c / t + d / t**2)


def d104(p: Sequence[float], t: mpmath.mpf) -> mpmath.mpf:
    """DIPPR 104."""
    a, b, c, d, e = (mp.mpf(v) for v in p)
    return a + b / t + c / t**3 + d / t**8 + e / t**9


def d105(p: Sequence[float], t: mpmath.mpf) -> mpmath.mpf:
    """DIPPR 105."""
    a, b, c, d = (mp.mpf(v) for v in p)
    return a / b ** (1 + ((c - t) / c) ** d)


def d106(p: Sequence[float], t: mpmath.mpf) -> mpmath.mpf:
    """DIPPR 106; the last parameter is tc."""
    a, b, c, d, e, tc = (mp.mpf(v) for v in p)
    tr = t / tc
    return a * ((tc - t) / tc) ** (b + c * tr + d * tr**2 + e * tr**3)


def d107(p: Sequence[float], t: mpmath.mpf) -> mpmath.mpf:
    """DIPPR 107."""
    a, b, c, d, e = (mp.mpf(v) for v in p)
    u, v = c / t, e / t
    return a + b * (u / mp.sinh(u)) ** 2 + d * (v / mp.cosh(v)) ** 2


CASES = [
    ("wagner_temperature", wagner(mp.mpf("2.5"), 5), [-7.8, 1.6, -2.1, -2.9, 560, 4.5e6]),
    ("wagner36_temperature", wagner(3, 6), [-7.8, 1.6, -2.1, -2.9, 560, 4.5e6]),
    ("wagner_temperature", wagner(mp.mpf("2.5"), 5), [-6.9, 1.2, -1.5, -1.8, 450, 3.0e6]),
    ("dippr_100_temperature", d100, [2, 0.5, 0, 0, 0]),
    ("dippr_100_temperature", d100, [1, 0.5, 0.001, 0, 0]),
    ("dippr_101_temperature", d101, [1, -100, 0, 0, 0]),
    ("dippr_102_temperature", d102, [1, 1, 0, 0]),
    ("dippr_102_temperature", d102, [0.5, 0.8, 20, 0]),
    ("dippr_104_temperature", d104, [1, 100, 0, 0, 0]),
    ("dippr_105_temperature", d105, [1, 0.25, 600, 0.3]),
    ("dippr_106_temperature", d106, [0.5, 0.3, 0, 0, 0, 600]),
    ("dippr_107_temperature", d107, [1, 100, 500, 0, 300]),
]
TEMPS = [250.0, 300.0, 340.0, 420.0]


def main() -> int:
    """Write the reference file."""
    lines = [
        "# generator: tools/oracle/gen_inverse.py; mpmath " + mpmath.__version__ + "; 60 digits",
        "# rule: y = form(t) at 60 digits; the crate must find t within 1e-8 relative",
        "# columns: name, params (coefficients, then tc and pc where present), t, y, t_lo, t_hi",
    ]
    for name, form, params in CASES:
        for t in TEMPS:
            y = form(params, mp.mpf(t))
            p = " ".join(repr(float(v)) for v in params)
            lines.append("\t".join([name, p, repr(t), repr(float(y)), "200.0", "450.0"]))
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
