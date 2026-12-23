"""Reference derivatives of the uncertain forms, at 50 digits (mpmath).

Writes tests/data/uncertain_reference.tsv: one row per function form and test point with the
value and the partial derivatives. The formulas are those of the module docs and spec/; the
Rust derivatives were not read. The points are test inputs, not property data.

Usage: python3 tools/oracle/uncertain_reference.py
"""

from collections.abc import Callable
from pathlib import Path
from typing import Any

import mpmath as mp

mp.mp.dps = 50
R = mp.mpf("8.31446261815324")
Num = Any


def cg_tc(s: Num) -> Num:
    """Constantinou-Gani critical temperature."""
    return mp.mpf("181.128") * mp.log(s)


def cg_tb(s: Num) -> Num:
    """Constantinou-Gani boiling temperature."""
    return mp.mpf("204.359") * mp.log(s)


def cg_tm(s: Num) -> Num:
    """Constantinou-Gani melting temperature."""
    return mp.mpf("102.425") * mp.log(s)


def cg_pc(s: Num) -> Num:
    """Constantinou-Gani critical pressure."""
    d = s + mp.mpf("0.10022")
    return (1 / (d * d) + mp.mpf("1.3705")) * mp.mpf(10) ** 5


def cg_vc(s: Num) -> Num:
    """Constantinou-Gani critical volume."""
    return (s - mp.mpf("0.00435")) * mp.mpf("1e-3")


def cg_omega(s: Num) -> Num:
    """Constantinou-Gani-O'Connell acentric factor."""
    return mp.mpf("0.4085") * mp.power(mp.log(s + mp.mpf("1.1507")), 1 / mp.mpf("0.5050"))


def joback_tb(s: Num) -> Num:
    """Joback boiling temperature."""
    return 198 + s


def joback_tm(s: Num) -> Num:
    """Joback melting temperature."""
    return mp.mpf("122.5") + s


def joback_tc(tb: Num, s: Num) -> Num:
    """Joback critical temperature."""
    return tb / ((mp.mpf("0.584") + mp.mpf("0.965") * s) - s * s)


def joback_pc(atoms: Num, s: Num) -> Num:
    """Joback critical pressure."""
    d = (mp.mpf("0.113") + mp.mpf("0.0032") * atoms) - s
    return mp.mpf(10) ** 5 / (d * d)


def rackett_volume(tc: Num, pc: Num, zra: Num, t: Num) -> Num:
    """Rackett saturated liquid volume."""
    w = (tc - t) / tc
    return (R * tc / pc) * mp.power(zra, 1 + mp.power(w, mp.mpf(2) / 7))


def rackett_volume_ref(tc: Num, zra: Num, t_ref: Num, v_ref: Num, t: Num) -> Num:
    """Rackett volume from a reference volume."""
    w = (tc - t) / tc
    wr = (tc - t_ref) / tc
    return v_ref * mp.power(zra, mp.power(w, mp.mpf(2) / 7) - mp.power(wr, mp.mpf(2) / 7))


def costald_volume(tc: Num, v_star: Num, omega: Num, t: Num) -> Num:
    """COSTALD saturated liquid volume."""
    tr = t / tc
    w = (tc - t) / tc
    w13 = mp.cbrt(w)
    v0 = (
        1
        - mp.mpf("1.52816") * w13
        + mp.mpf("1.43907") * w13**2
        - mp.mpf("0.81446") * w
        + mp.mpf("0.190454") * w13 * w
    )
    n = (
        -mp.mpf("0.296123")
        + mp.mpf("0.386914") * tr
        - mp.mpf("0.0427258") * tr**2
        - mp.mpf("0.0480645") * tr**3
    )
    vd = n / (tr - mp.mpf("1.00001"))
    return v_star * v0 * (1 - omega * vd)



def joback_vc(s: Num) -> Num:
    """Joback critical volume."""
    return (mp.mpf("17.5") + s) * mp.mpf("1e-6")


def joback_hf(s: Num) -> Num:
    """Joback enthalpy of formation."""
    return (mp.mpf("68.29") + s) * 1000


def joback_gf(s: Num) -> Num:
    """Joback Gibbs energy of formation."""
    return (mp.mpf("53.88") + s) * 1000


def joback_hvap(s: Num) -> Num:
    """Joback enthalpy of vaporization."""
    return (mp.mpf("15.30") + s) * 1000


def joback_hfus(s: Num) -> Num:
    """Joback enthalpy of fusion."""
    return (mp.mpf("-0.88") + s) * 1000


def lydersen_tc(tb: Num, s: Num) -> Num:
    """Lydersen critical temperature."""
    return tb / ((mp.mpf("0.567") + s) - s * s)


def lydersen_pc(mw: Num, s: Num) -> Num:
    """Lydersen critical pressure."""
    d = mp.mpf("0.34") + s
    return (101325 * mw) / (d * d)


def lydersen_vc(s: Num) -> Num:
    """Lydersen critical volume."""
    return (40 + s) * mp.mpf("1e-6")


def lorentz_sigma(a: Num, b: Num) -> Num:
    """Lorentz combining rule."""
    return (a + b) / 2


def berthelot_epsilon(a: Num, b: Num, k: Num) -> Num:
    """Berthelot combining rule."""
    return (1 - k) * mp.sqrt(a * b)


def letsou_stiel_viscosity(tc: Num, pc: Num, omega: Num, mw: Num, t: Num) -> Num:
    """Letsou-Stiel liquid viscosity."""
    tr = t / tc
    e0 = (mp.mpf("1.5174") - mp.mpf("2.135") * tr + mp.mpf("0.75") * tr**2) * mp.mpf("1e-5")
    e1 = (mp.mpf("4.2552") - mp.mpf("7.674") * tr + mp.mpf("3.4") * tr**2) * mp.mpf("1e-5")
    xi = mp.mpf("2173.424") * mp.power(tc, mp.mpf(1) / 6) / mp.sqrt(mw)
    xi = xi / mp.power(pc, mp.mpf(2) / 3)
    return (e0 + omega * e1) / xi


def chapman_enskog_viscosity(mw: Num, sigma: Num, eps_k: Num, t: Num) -> Num:
    """Chapman-Enskog viscosity with the Neufeld collision integral."""
    ts = t / eps_k
    om = (
        mp.mpf("1.16145") * mp.power(ts, mp.mpf("-0.14874"))
        + mp.mpf("0.52487") * mp.exp(mp.mpf("-0.77320") * ts)
        + mp.mpf("2.16178") * mp.exp(mp.mpf("-2.43787") * ts)
    )
    return mp.mpf("2.669e-6") * mp.sqrt(mw * t) / (sigma * sigma * om)


def sato_riedel_conductivity(tc: Num, tb: Num, mw: Num, t: Num) -> Num:
    """Sato-Riedel liquid thermal conductivity."""
    e = mp.mpf(2) / 3
    w = (tc - t) / tc
    wb = (tc - tb) / tc
    return (mp.mpf("1.11") / mp.sqrt(mw)) * (3 + 20 * mp.power(w, e)) / (3 + 20 * mp.power(wb, e))


POINTS: list[tuple[Callable[..., Num], list[list[str]]]] = [
    (cg_tc, [["2.0"], ["5.5"], ["1.3"]]),
    (cg_tb, [["2.0"], ["7.1"]]),
    (cg_tm, [["2.0"], ["3.3"]]),
    (cg_pc, [["1.0"], ["-0.05"], ["2.5"]]),
    (cg_vc, [["0.3"], ["1.7"]]),
    (cg_omega, [["0.5"], ["2.0"], ["4.0"]]),
    (joback_tb, [["100.0"], ["-50.0"]]),
    (joback_tm, [["100.0"], ["-50.0"]]),
    (joback_tc, [["400.0", "0.2"], ["600.0", "0.7"]]),
    (joback_pc, [["30.0", "0.1"], ["10.0", "0.05"]]),
    (rackett_volume, [["500.0", "4.0e6", "0.27", "300.0"], ["450.0", "3.0e6", "0.3", "449.0"]]),
    (
        rackett_volume_ref,
        [
            ["500.0", "0.27", "290.0", "1.0e-4", "350.0"],
            ["450.0", "0.3", "300.0", "8.0e-5", "440.0"],
        ],
    ),
    (costald_volume, [["500.0", "1.0e-4", "0.3", "300.0"], ["600.0", "2.0e-4", "0.1", "450.0"]]),
    (joback_vc, [["10.0"], ["-5.0"]]),
    (joback_hf, [["10.0"], ["-5.0"]]),
    (joback_gf, [["10.0"], ["-5.0"]]),
    (joback_hvap, [["10.0"], ["-5.0"]]),
    (joback_hfus, [["10.0"], ["-5.0"]]),
    (lydersen_tc, [["300.0", "0.25"], ["400.0", "0.6"]]),
    (lydersen_pc, [["100.0", "0.2"], ["50.0", "-0.1"]]),
    (lydersen_vc, [["0.2"], ["-10.0"]]),
    (lorentz_sigma, [["3.0", "3.5"], ["2.0", "5.0"]]),
    (berthelot_epsilon, [["100.0", "120.0", "0.1"], ["30.0", "250.0", "-0.2"]]),
    (
        letsou_stiel_viscosity,
        [["600.0", "3.0e6", "0.3", "100.0", "350.0"], ["500.0", "4.0e6", "0.1", "50.0", "300.0"]],
    ),
    (
        chapman_enskog_viscosity,
        [["30.0", "4.0", "200.0", "400.0"], ["16.0", "3.5", "100.0", "250.0"]],
    ),
    (
        sato_riedel_conductivity,
        [["600.0", "400.0", "100.0", "300.0"], ["500.0", "350.0", "50.0", "450.0"]],
    ),
]


def partial(fn: Callable[..., Num], x: list[Num], k: int) -> Num:
    """Return the derivative of fn with respect to argument k at x."""

    def one(t: Num) -> Num:
        return fn(*x[:k], t, *x[k + 1 :])

    return mp.diff(one, x[k])


def main() -> None:
    """Write the reference file."""
    out = Path(__file__).resolve().parents[2] / "tests" / "data" / "uncertain_reference.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    head = "# generated by tools/oracle/uncertain_reference.py (mpmath, 50 digits)"
    lines = [head + "; name, n, x..., value, gradient..."]
    for fn, pts in POINTS:
        for p in pts:
            x = [mp.mpf(v) for v in p]
            grad = [mp.nstr(partial(fn, x, k), 30) for k in range(len(x))]
            tail = [str(len(x)), *p, mp.nstr(fn(*x), 30), *grad]
            # one row for the _u form and one for the _propagate form (the specs name both)
            names = (fn.__name__ + "_u", fn.__name__ + "_propagate")
            lines.extend("\t".join([name, *tail]) for name in names)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
