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


def eucken_conductivity(mw: Num, cv: Num, eta: Num) -> Num:
    """Eucken gas conductivity."""
    return eta * (cv + mp.mpf("2.25") * R) / (mw * mp.mpf("1e-3"))


def eucken_modified_conductivity(mw: Num, cv: Num, eta: Num) -> Num:
    """Return the modified Eucken gas conductivity."""
    return eta * (mp.mpf("1.32") * cv + mp.mpf("1.77") * R) / (mw * mp.mpf("1e-3"))


def antoine_pressure(a: Num, b: Num, c: Num, t: Num) -> Num:
    """Antoine vapor pressure, base 10."""
    return mp.power(10, a - b / (t + c))


def antoine_temperature(a: Num, b: Num, c: Num, p: Num) -> Num:
    """Antoine temperature from the pressure."""
    return b / (a - mp.log10(p)) - c


def _lk_terms(tr: Num) -> tuple[Num, Num]:
    """Lee-Kesler f0 and f1."""
    f0 = mp.mpf("5.92714") - mp.mpf("6.09648") / tr - mp.mpf("1.28862") * mp.log(tr)
    f0 += mp.mpf("0.169347") * tr**6
    f1 = mp.mpf("15.2518") - mp.mpf("15.6875") / tr - mp.mpf("13.4721") * mp.log(tr)
    f1 += mp.mpf("0.43577") * tr**6
    return f0, f1


def lee_kesler_pressure(tc: Num, pc: Num, omega: Num, t: Num) -> Num:
    """Lee-Kesler vapor pressure."""
    f0, f1 = _lk_terms(t / tc)
    return pc * mp.exp(f0 + omega * f1)


def ambrose_walton_pressure(tc: Num, pc: Num, omega: Num, t: Num) -> Num:
    """Ambrose-Walton vapor pressure."""
    tau = (tc - t) / tc
    tr = t / tc
    rows = [
        ("-5.97616", "1.29874", "-0.60394", "-1.06841"),
        ("-5.03365", "1.11505", "-5.41217", "-7.46628"),
        ("-0.64771", "2.41539", "-4.26979", "3.25259"),
    ]
    g = [
        (
            mp.mpf(q0) * tau
            + mp.mpf(q1) * tau ** mp.mpf("1.5")
            + mp.mpf(q2) * tau ** mp.mpf("2.5")
            + mp.mpf(q3) * tau**5
        )
        / tr
        for q0, q1, q2, q3 in rows
    ]
    return pc * mp.exp(g[0] + omega * g[1] + omega * omega * g[2])


def acentric_factor(pc: Num, psat: Num) -> Num:
    """Acentric factor from a pressure at 0.7 tc."""
    return -mp.log10(psat / pc) - 1


def lee_kesler_acentric(tc: Num, pc: Num, tb: Num) -> Num:
    """Lee-Kesler acentric factor."""
    f0, f1 = _lk_terms(tb / tc)
    return (mp.log(mp.mpf(101325) / pc) - f0) / f1


def watson_enthalpy(tc: Num, t_ref: Num, h_ref: Num, n: Num, t: Num) -> Num:
    """Watson scaling."""
    return h_ref * mp.power((tc - t) / (tc - t_ref), n)


def pitzer_enthalpy(tc: Num, omega: Num, t: Num) -> Num:
    """Pitzer enthalpy of vaporization."""
    w = (tc - t) / tc
    return (
        R
        * tc
        * (mp.mpf("7.08") * w ** mp.mpf("0.354") + mp.mpf("10.95") * omega * w ** mp.mpf("0.456"))
    )


def riedel_enthalpy(tc: Num, pc: Num, tb: Num) -> Num:
    """Riedel enthalpy of vaporization at tb."""
    tbr = tb / tc
    k = mp.mpf("1.093") * R * tc * tbr
    return k * (mp.log(pc / mp.mpf("1e5")) - mp.mpf("1.013")) / (mp.mpf("0.930") - tbr)


def chen_enthalpy(tc: Num, pc: Num, tb: Num) -> Num:
    """Chen enthalpy of vaporization at tb."""
    tbr = tb / tc
    k = R * tc * tbr
    num = mp.mpf("3.978") * tbr - mp.mpf("3.958") + mp.mpf("1.555") * mp.log(pc / mp.mpf("1e5"))
    return k * num / (mp.mpf("1.07") - tbr)


def record_eval_antoine(t: Num) -> Num:
    """Record form antoine: 5.0, 1200.0, -40.0."""
    return antoine_pressure(mp.mpf("5.0"), mp.mpf("1200.0"), mp.mpf("-40.0"), t)


def _wagner(t: Num, e3: Num, e4: Num) -> Num:
    """Wagner form of a record: [-7.5, 1.6, -2.5, -3.0], tc 560, pc 4.5e6."""
    tc = mp.mpf(560)
    tau = (tc - t) / tc
    s = mp.mpf("-7.5") * tau + mp.mpf("1.6") * tau ** mp.mpf("1.5")
    s += mp.mpf("-2.5") * tau**e3 + mp.mpf("-3.0") * tau**e4
    return mp.mpf("4.5e6") * mp.exp(tc / t * s)


def record_eval_wagner25(t: Num) -> Num:
    """Record form wagner25."""
    return _wagner(t, mp.mpf("2.5"), mp.mpf(5))


def record_eval_wagner36(t: Num) -> Num:
    """Record form wagner36."""
    return _wagner(t, mp.mpf(3), mp.mpf(6))


def record_eval_dippr100(t: Num) -> Num:
    """Record form dippr100: 2, 0.5, 1e-3, 1e-6, 1e-9."""
    return (
        2
        + mp.mpf("0.5") * t
        + mp.mpf("1e-3") * t**2
        + mp.mpf("1e-6") * t**3
        + mp.mpf("1e-9") * t**4
    )


def record_eval_dippr101(t: Num) -> Num:
    """Record form dippr101: 20, -2000, -1.5, 1e-5, 2."""
    return mp.exp(20 + mp.mpf(-2000) / t + mp.mpf("-1.5") * mp.log(t) + mp.mpf("1e-5") * t**2)


def record_eval_dippr102(t: Num) -> Num:
    """Record form dippr102: 1e-6, 0.8, 100, 1000."""
    return mp.mpf("1e-6") * t ** mp.mpf("0.8") / (1 + mp.mpf(100) / t + mp.mpf(1000) / (t * t))


def record_eval_dippr104(t: Num) -> Num:
    """Record form dippr104: 0.1, -50, 1e6, -1e18, 1e20."""
    return (
        mp.mpf("0.1")
        - 50 / t
        + mp.mpf("1e6") / t**3
        - mp.mpf("1e18") / t**8
        + mp.mpf("1e20") / t**9
    )


def record_eval_dippr105(t: Num) -> Num:
    """Record form dippr105: 100, 0.25, 600, 0.28."""
    w = (600 - t) / 600
    return 100 / mp.power(mp.mpf("0.25"), 1 + mp.power(w, mp.mpf("0.28")))


def record_eval_dippr106(t: Num) -> Num:
    """Record form dippr106: 5e4, 0.38, 0.1, -0.05, 0.02, tc 500."""
    w = (500 - t) / 500
    tr = t / 500
    e = mp.mpf("0.38") + mp.mpf("0.1") * tr - mp.mpf("0.05") * tr**2 + mp.mpf("0.02") * tr**3
    return mp.mpf("5e4") * mp.power(w, e)


def record_eval_dippr107(t: Num) -> Num:
    """Record form dippr107: 29000, 90000, 2000, 60000, 900."""
    u = mp.mpf(2000) / t
    v = mp.mpf(900) / t
    return 29000 + 90000 * (u / mp.sinh(u)) ** 2 + 60000 * (v / mp.cosh(v)) ** 2


def record_eval_nasa7(t: Num) -> Num:
    """Record form nasa7: 3.5, 1e-3, -2e-7, 1e-10, -1e-14."""
    return (
        mp.mpf("3.5")
        + mp.mpf("1e-3") * t
        - mp.mpf("2e-7") * t**2
        + mp.mpf("1e-10") * t**3
        - mp.mpf("1e-14") * t**4
    )


def record_eval_shomate(t: Num) -> Num:
    """Record form shomate: 25, 50, -20, 5, 0.1."""
    s = t / 1000
    return 25 + 50 * s - 20 * s**2 + 5 * s**3 + mp.mpf("0.1") / s**2


POINTS: list[tuple[Callable[..., Num], list[list[str]]]] = [
    (eucken_conductivity, [["44.0", "30.0", "1.0e-5"], ["16.0", "25.0", "2.0e-5"]]),
    (eucken_modified_conductivity, [["44.0", "30.0", "1.0e-5"], ["16.0", "25.0", "2.0e-5"]]),
    (antoine_pressure, [["5.0", "1200.0", "-40.0", "350.0"], ["8.0", "1500.0", "20.0", "300.0"]]),
    (
        antoine_temperature,
        [["5.0", "1200.0", "-40.0", "1.0e3"], ["8.0", "1500.0", "20.0", "1.0e4"]],
    ),
    (
        lee_kesler_pressure,
        [["560.0", "4.5e6", "0.35", "300.0"], ["560.0", "4.5e6", "0.2", "559.0"]],
    ),
    (
        ambrose_walton_pressure,
        [["560.0", "4.5e6", "0.35", "300.0"], ["560.0", "4.5e6", "0.2", "559.0"]],
    ),
    (acentric_factor, [["4.5e6", "5.0e5"], ["3.0e6", "1.0e6"]]),
    (lee_kesler_acentric, [["640.0", "3.2e6", "400.0"], ["560.0", "4.5e6", "350.0"]]),
    (
        watson_enthalpy,
        [
            ["560.0", "350.0", "30000.0", "0.38", "300.0"],
            ["560.0", "350.0", "30000.0", "1.2", "400.0"],
        ],
    ),
    (pitzer_enthalpy, [["560.0", "0.35", "300.0"], ["560.0", "0.1", "500.0"]]),
    (riedel_enthalpy, [["560.0", "4.5e6", "350.0"], ["600.0", "3.0e6", "400.0"]]),
    (chen_enthalpy, [["560.0", "4.5e6", "350.0"], ["600.0", "3.0e6", "400.0"]]),
    (record_eval_antoine, [["350.0"], ["400.0"]]),
    (record_eval_wagner25, [["400.0"], ["300.0"]]),
    (record_eval_wagner36, [["400.0"], ["300.0"]]),
    (record_eval_dippr100, [["300.0"], ["350.0"]]),
    (record_eval_dippr101, [["300.0"], ["350.0"]]),
    (record_eval_dippr102, [["300.0"], ["350.0"]]),
    (record_eval_dippr104, [["300.0"], ["350.0"]]),
    (record_eval_dippr105, [["400.0"], ["300.0"]]),
    (record_eval_dippr106, [["300.0"], ["400.0"]]),
    (record_eval_dippr107, [["300.0"], ["350.0"]]),
    (record_eval_nasa7, [["500.0"], ["800.0"]]),
    (record_eval_shomate, [["500.0"], ["800.0"]]),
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
            # a record form is the function record_eval; its form name is the last column
            base, _, form = fn.__name__.partition("record_eval_")
            if fn.__name__.startswith("record_eval_"):
                base, tail = "record_eval", [*tail, form]
            else:
                base = fn.__name__
            names = (base + "_u", base + "_propagate")
            lines.extend("\t".join([name, *tail]) for name in names)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
