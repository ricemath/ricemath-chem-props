"""The formulas of every function, written once for two number backends.

`Mp` evaluates in mpmath at the working precision (route O and route S). `F64` evaluates in
numpy float64 in the operation order of the module docs of the crate: it is the float mirror
that sets the tolerance factor `k` of each fixture key (it is not code under test, and the
crate does not use it). A case is a dict of lists of Python floats (exact float32 values).

Every formula is written from the equations as the seed author recalls them from the published
literature (every citation is `read: none`). No code of another property library (for example
the Python packages `chemicals` or `thermo`) was read, run or copied.

A formula takes `(b, c, t, x)`: the backend, the case, the temperature of the row (None when the
function has none) and the extra arguments `x` of the row. It returns the list of outputs.
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Any

import mpmath
import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

Num = Any
Case = dict[str, list[float]]

# The molar gas constant in J/(mol K): the exact product of the SI 2019 values of the Avogadro
# and Boltzmann constants.
R_TEXT = "8.31446261815324"
ATM = 101325.0
BAR = 1.0e5


class Mp:
    """mpmath at the current working precision."""

    def num(self, v: float | str) -> Num:
        """Return `v` as an mpf (a float is exact; a string is a decimal constant)."""
        return mpmath.mpf(v)

    def exp(self, v: Num) -> Num:
        """Return e^v."""
        return mpmath.exp(v)

    def log(self, v: Num) -> Num:
        """Return ln v."""
        return mpmath.log(v)

    def log10(self, v: Num) -> Num:
        """Return log10 v."""
        return mpmath.log10(v)

    def exp10(self, v: Num) -> Num:
        """Return 10^v."""
        return mpmath.power(10, v)

    def pow(self, v: Num, p: Num) -> Num:
        """Return v^p."""
        return mpmath.power(v, p)

    def sqrt(self, v: Num) -> Num:
        """Return the square root."""
        return mpmath.sqrt(v)

    def cbrt(self, v: Num) -> Num:
        """Return the cube root."""
        return mpmath.cbrt(v)

    def sinh(self, v: Num) -> Num:
        """Return sinh v."""
        return mpmath.sinh(v)

    def cosh(self, v: Num) -> Num:
        """Return cosh v."""
        return mpmath.cosh(v)


class F64:
    """numpy float64, one rounding per operation."""

    def num(self, v: float | str) -> Num:
        """Return `v` as the nearest float64."""
        return np.float64(float(v))

    def exp(self, v: Num) -> Num:
        """Return e^v."""
        return np.exp(v)

    def log(self, v: Num) -> Num:
        """Return ln v."""
        return np.log(v)

    def log10(self, v: Num) -> Num:
        """Return log10 v."""
        return np.log10(v)

    def exp10(self, v: Num) -> Num:
        """Return 10^v."""
        return np.power(np.float64(10.0), v)

    def pow(self, v: Num, p: Num) -> Num:
        """Return v^p."""
        return np.power(v, p)

    def sqrt(self, v: Num) -> Num:
        """Return the square root."""
        return np.sqrt(v)

    def cbrt(self, v: Num) -> Num:
        """Return the cube root."""
        return np.cbrt(v)

    def sinh(self, v: Num) -> Num:
        """Return sinh v."""
        return np.sinh(v)

    def cosh(self, v: Num) -> Num:
        """Return cosh v."""
        return np.cosh(v)


Backend = Mp | F64


def f(b: Backend, c: Case, name: str, i: int = 0) -> Num:
    """Return entry `i` of the case field `name` as a backend number."""
    return b.num(c[name][i])


def arr(b: Backend, c: Case, name: str) -> list[Num]:
    """Return the case field `name` as backend numbers."""
    return [b.num(v) for v in c[name]]


def gas(b: Backend) -> Num:
    """Return the gas constant (J/(mol K))."""
    return b.num(R_TEXT)


def two_sevenths(b: Backend) -> Num:
    """Return 2/7: in the mirror the float64 quotient `2.0 / 7.0`, as in the crate."""
    return b.num(2.0) / b.num(7.0)


# ---- vapor (seed) -------------------------------------------------------------------------


def antoine_pressure(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Antoine: p = 10^(a - b / (t + c))."""
    d = b.num(t) + f(b, c, "c")
    return [b.exp10(f(b, c, "a") - f(b, c, "b") / d)]


def antoine_temperature(b: Backend, c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Antoine inverse: t = b / (a - log10 p) - c; NaN (NoValue) unless b / (a - log10 p) > 0."""
    d = f(b, c, "a") - b.log10(b.num(x[0]))
    q = f(b, c, "b") / d
    if not q > 0:
        return [b.num(float("nan"))]
    return [q - f(b, c, "c")]


def wagner_general(b: Backend, c: Case, t: Num, exps: tuple[float, float]) -> Num:
    """Wagner: ln(p / pc) = (tc / t)(A tau + B tau^1.5 + C tau^e3 + D tau^e4)."""
    a = arr(b, c, "coef")
    tc, pc, tt = f(b, c, "tc"), f(b, c, "pc"), b.num(t)
    tau = (tc - tt) / tc
    s = ((a[0] * tau + a[1] * b.pow(tau, b.num(1.5))) + a[2] * b.pow(tau, b.num(exps[0]))) + a[
        3
    ] * b.pow(tau, b.num(exps[1]))
    return pc * b.exp((tc / tt) * s)


def wagner_pressure(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Wagner 2.5-5 form."""
    return [wagner_general(b, c, t, (2.5, 5.0))]


def wagner36_pressure(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Wagner 3-6 form."""
    return [wagner_general(b, c, t, (3.0, 6.0))]


# ---- groups (seed) ------------------------------------------------------------------------


def group_sum(b: Backend, c: Case, _t: Num, _x: Sequence[float]) -> list[Num]:
    """Sum of counts times contributions, in index order."""
    acc = b.num(0.0)
    for n, v in zip(arr(b, c, "counts"), arr(b, c, "values"), strict=True):
        acc = acc + n * v
    return [acc]


# ---- vapor_cs -----------------------------------------------------------------------------


def lk_parts(b: Backend, tr: Num) -> tuple[Num, Num]:
    """Return the Lee-Kesler f0 and f1 at the reduced temperature tr."""
    ln_tr = b.log(tr)
    tr6 = b.pow(tr, b.num(6.0))
    f0 = ((b.num("5.92714") - b.num("6.09648") / tr) - b.num("1.28862") * ln_tr) + b.num(
        "0.169347"
    ) * tr6
    f1 = ((b.num("15.2518") - b.num("15.6875") / tr) - b.num("13.4721") * ln_tr) + b.num(
        "0.43577"
    ) * tr6
    return f0, f1


def lee_kesler_pressure(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Lee-Kesler: p = pc exp(f0 + omega f1)."""
    tc, pc, om = f(b, c, "tc"), f(b, c, "pc"), f(b, c, "omega")
    f0, f1 = lk_parts(b, b.num(t) / tc)
    return [pc * b.exp(f0 + om * f1)]


AW = (
    ("-5.97616", "1.29874", "-0.60394", "-1.06841"),
    ("-5.03365", "1.11505", "-5.41217", "-7.46628"),
    ("-0.64771", "2.41539", "-4.26979", "3.25259"),
)


def ambrose_walton_pressure(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Ambrose-Walton: ln(p / pc) = f0 + omega f1 + omega^2 f2."""
    tc, pc, om = f(b, c, "tc"), f(b, c, "pc"), f(b, c, "omega")
    tt = b.num(t)
    tau = (tc - tt) / tc
    tr = tt / tc
    p15, p25, p5 = b.pow(tau, b.num(1.5)), b.pow(tau, b.num(2.5)), b.pow(tau, b.num(5.0))
    parts = []
    for k in AW:
        q = [b.num(v) for v in k]
        parts.append((((q[0] * tau + q[1] * p15) + q[2] * p25) + q[3] * p5) / tr)
    return [pc * b.exp((parts[0] + om * parts[1]) + (om * om) * parts[2])]


def acentric_factor(b: Backend, c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Omega = -log10(psat / pc) - 1, psat at t = 0.7 tc."""
    return [-b.log10(b.num(x[0]) / f(b, c, "pc")) - b.num(1.0)]


def lee_kesler_acentric(b: Backend, c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Lee-Kesler estimate of omega from tb, tc, pc (pc in Pa)."""
    tc, pc = f(b, c, "tc"), f(b, c, "pc")
    f0, f1 = lk_parts(b, b.num(x[0]) / tc)
    return [(b.log(b.num(ATM) / pc) - f0) / f1]


# ---- dippr --------------------------------------------------------------------------------


def dippr_100(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """DIPPR 100: A + B t + C t^2 + D t^3 + E t^4 (Horner)."""
    k, tt = arr(b, c, "c"), b.num(t)
    return [(((k[4] * tt + k[3]) * tt + k[2]) * tt + k[1]) * tt + k[0]]


def dippr_101(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """DIPPR 101: exp(A + B / t + C ln t + D t^E)."""
    k, tt = arr(b, c, "c"), b.num(t)
    return [b.exp(((k[0] + k[1] / tt) + k[2] * b.log(tt)) + k[3] * b.pow(tt, k[4]))]


def dippr_102(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """DIPPR 102: A t^B / (1 + C / t + D / t^2)."""
    k, tt = arr(b, c, "c"), b.num(t)
    return [(k[0] * b.pow(tt, k[1])) / ((b.num(1.0) + k[2] / tt) + k[3] / (tt * tt))]


def dippr_104(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """DIPPR 104: A + B / t + C / t^3 + D / t^8 + E / t^9."""
    k, tt = arr(b, c, "c"), b.num(t)
    t3 = (tt * tt) * tt
    t8 = (t3 * t3) * (tt * tt)
    t9 = t8 * tt
    return [(((k[0] + k[1] / tt) + k[2] / t3) + k[3] / t8) + k[4] / t9]


def dippr_105(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """DIPPR 105: A / B^(1 + (1 - t / C)^D)."""
    k, tt = arr(b, c, "c"), b.num(t)
    w = (k[2] - tt) / k[2]
    return [k[0] / b.pow(k[1], b.num(1.0) + b.pow(w, k[3]))]


def dippr_106(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """DIPPR 106: A (1 - tr)^(B + C tr + D tr^2 + E tr^3)."""
    k, tt, tc = arr(b, c, "c"), b.num(t), f(b, c, "tc")
    tr = tt / tc
    w = (tc - tt) / tc
    tr2 = tr * tr
    e = ((k[1] + k[2] * tr) + k[3] * tr2) + k[4] * (tr2 * tr)
    return [k[0] * b.pow(w, e)]


def dippr_107(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """DIPPR 107: A + B ((C / t) / sinh(C / t))^2 + D ((E / t) / cosh(E / t))^2."""
    k, tt = arr(b, c, "c"), b.num(t)
    u, v = k[2] / tt, k[4] / tt
    su, cv = u / b.sinh(u), v / b.cosh(v)
    return [(k[0] + k[1] * (su * su)) + k[3] * (cv * cv)]


# ---- nasa ---------------------------------------------------------------------------------


def nasa7_cp_r(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """NASA 7-term cp/R."""
    a, tt = arr(b, c, "a"), b.num(t)
    return [(((a[4] * tt + a[3]) * tt + a[2]) * tt + a[1]) * tt + a[0]]


def nasa7_h_rt(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """NASA 7-term h/(R t)."""
    a, tt = arr(b, c, "a"), b.num(t)
    p = ((((a[4] / b.num(5.0)) * tt + a[3] / b.num(4.0)) * tt + a[2] / b.num(3.0)) * tt + a[
        1
    ] / b.num(2.0)) * tt + a[0]
    return [p + a[5] / tt]


def nasa7_s_r(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """NASA 7-term s/R."""
    a, tt = arr(b, c, "a"), b.num(t)
    p = ((((a[4] / b.num(4.0)) * tt + a[3] / b.num(3.0)) * tt + a[2] / b.num(2.0)) * tt + a[
        1
    ]) * tt
    return [(a[0] * b.log(tt) + p) + a[6]]


def nasa9_poly(b: Backend, a: list[Num], tt: Num, div: tuple[float, ...]) -> Num:
    """Return t (a3/d0 + t (a4/d1 + t (a5/d2 + t a6/d3)))."""
    q = [a[3 + i] / b.num(d) for i, d in enumerate(div)]
    return tt * (q[0] + tt * (q[1] + tt * (q[2] + tt * q[3])))


def nasa9_cp_r(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """NASA 9-term cp/R."""
    a, tt = arr(b, c, "a"), b.num(t)
    return [((a[0] / tt + a[1]) / tt + a[2]) + nasa9_poly(b, a, tt, (1.0, 1.0, 1.0, 1.0))]


def nasa9_h_rt(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """NASA 9-term h/(R t)."""
    a, tt = arr(b, c, "a"), b.num(t)
    head = (-a[0] / tt + a[1] * b.log(tt)) / tt + a[2]
    return [(head + nasa9_poly(b, a, tt, (2.0, 3.0, 4.0, 5.0))) + a[7] / tt]


def nasa9_s_r(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """NASA 9-term s/R."""
    a, tt = arr(b, c, "a"), b.num(t)
    head = (-a[0] / (b.num(2.0) * tt) - a[1]) / tt + a[2] * b.log(tt)
    return [(head + nasa9_poly(b, a, tt, (1.0, 2.0, 3.0, 4.0))) + a[8]]


def shomate_cp(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Shomate cp in J/(mol K), s = t / 1000."""
    k = arr(b, c, "c")
    s = b.num(t) / b.num(1000.0)
    return [(k[0] + s * (k[1] + s * (k[2] + s * k[3]))) + k[4] / (s * s)]


def shomate_enthalpy(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Shomate H - H(298.15 K) in kJ/mol."""
    k = arr(b, c, "c")
    s = b.num(t) / b.num(1000.0)
    p = s * (k[0] + s * (k[1] / b.num(2.0) + s * (k[2] / b.num(3.0) + s * (k[3] / b.num(4.0)))))
    return [((p - k[4] / s) + k[5]) - k[7]]


def shomate_entropy(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Shomate S in J/(mol K)."""
    k = arr(b, c, "c")
    s = b.num(t) / b.num(1000.0)
    p = s * (k[1] + s * (k[2] / b.num(2.0) + s * (k[3] / b.num(3.0))))
    return [((k[0] * b.log(s) + p) - k[4] / (b.num(2.0) * (s * s))) + k[6]]


# ---- density ------------------------------------------------------------------------------


def rackett_volume(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Rackett (Spencer-Danner): v = (R tc / pc) zra^(1 + (1 - tr)^(2/7))."""
    tc, pc, z = f(b, c, "tc"), f(b, c, "pc"), f(b, c, "zra")
    w = (tc - b.num(t)) / tc
    return [((gas(b) * tc) / pc) * b.pow(z, b.num(1.0) + b.pow(w, two_sevenths(b)))]


def rackett_volume_ref(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Rackett with a reference point: v = v_ref zra^phi."""
    tc, z, tref, vref = f(b, c, "tc"), f(b, c, "zra"), f(b, c, "t_ref"), f(b, c, "v_ref")
    e = two_sevenths(b)
    phi = b.pow((tc - b.num(t)) / tc, e) - b.pow((tc - tref) / tc, e)
    return [vref * b.pow(z, phi)]


COSTALD_V0 = ("-1.52816", "1.43907", "-0.81446", "0.190454")
COSTALD_VD = ("-0.296123", "0.386914", "-0.0427258", "-0.0480645")


def costald_volume(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """COSTALD (Hankinson-Thomson) saturated liquid volume."""
    tc, vs, om = f(b, c, "tc"), f(b, c, "v_star"), f(b, c, "omega")
    tt = b.num(t)
    tr = tt / tc
    w = (tc - tt) / tc
    w13 = b.cbrt(w)
    p, q = [b.num(v) for v in COSTALD_V0], [b.num(v) for v in COSTALD_VD]
    v0 = (((b.num(1.0) + p[0] * w13) + p[1] * (w13 * w13)) + p[2] * w) + p[3] * (w13 * w)
    tr2 = tr * tr
    vd = (((q[0] + q[1] * tr) + q[2] * tr2) + q[3] * (tr2 * tr)) / (tr - b.num("1.00001"))
    return [(vs * v0) * (b.num(1.0) - om * vd)]


# ---- transport ----------------------------------------------------------------------------


def letsou_stiel_viscosity(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Letsou-Stiel liquid viscosity in Pa s (pc in Pa, mw in g/mol)."""
    tc, pc, om, mw = f(b, c, "tc"), f(b, c, "pc"), f(b, c, "omega"), f(b, c, "mw")
    tr = b.num(t) / tc
    tr2 = tr * tr
    e0 = ((b.num("1.5174") - b.num("2.135") * tr) + b.num("0.75") * tr2) * b.num("1e-5")
    e1 = ((b.num("4.2552") - b.num("7.674") * tr) + b.num("3.4") * tr2) * b.num("1e-5")
    sixth = b.num(1.0) / b.num(6.0)
    two_thirds = b.num(2.0) / b.num(3.0)
    xi = ((b.num("2173.424") * b.pow(tc, sixth)) / b.sqrt(mw)) / b.pow(pc, two_thirds)
    return [(e0 + om * e1) / xi]


def chapman_enskog_viscosity(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Chapman-Enskog gas viscosity with the Neufeld collision integral, in Pa s."""
    mw, sg, ek = f(b, c, "mw"), f(b, c, "sigma"), f(b, c, "eps_k")
    tt = b.num(t)
    ts = tt / ek
    om = (b.num("1.16145") * b.pow(ts, b.num("-0.14874")) + b.num("0.52487") * b.exp(
        b.num("-0.77320") * ts
    )) + b.num("2.16178") * b.exp(b.num("-2.43787") * ts)
    return [(b.num("2.669e-6") * b.sqrt(mw * tt)) / ((sg * sg) * om)]


def sato_riedel_conductivity(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Sato-Riedel liquid thermal conductivity in W/(m K)."""
    tc, tb, mw = f(b, c, "tc"), f(b, c, "tb"), f(b, c, "mw")
    e = b.num(2.0) / b.num(3.0)
    w = (tc - b.num(t)) / tc
    wb = (tc - tb) / tc
    top = b.num(3.0) + b.num(20.0) * b.pow(w, e)
    bottom = b.num(3.0) + b.num(20.0) * b.pow(wb, e)
    return [((b.num("1.11") / b.sqrt(mw)) * top) / bottom]


def eucken_conductivity(b: Backend, c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Eucken: k = eta (cv + 9 R / 4) / M."""
    mw = f(b, c, "mw")
    cv, eta = b.num(x[0]), b.num(x[1])
    return [(eta * (cv + b.num(2.25) * gas(b))) / (mw * b.num("1e-3"))]


def eucken_modified_conductivity(b: Backend, c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Return the modified Eucken k = eta (1.32 cv + 1.77 R) / M."""
    mw = f(b, c, "mw")
    cv, eta = b.num(x[0]), b.num(x[1])
    return [(eta * (b.num("1.32") * cv + b.num("1.77") * gas(b))) / (mw * b.num("1e-3"))]


# ---- vaporization -------------------------------------------------------------------------


def watson_enthalpy(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Watson: h = h_ref ((tc - t) / (tc - t_ref))^n."""
    tc, tref, href, n = f(b, c, "tc"), f(b, c, "t_ref"), f(b, c, "h_ref"), f(b, c, "n")
    return [href * b.pow((tc - b.num(t)) / (tc - tref), n)]


def pitzer_enthalpy(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Pitzer: h / (R tc) = 7.08 (1 - tr)^0.354 + 10.95 omega (1 - tr)^0.456."""
    tc, om = f(b, c, "tc"), f(b, c, "omega")
    w = (tc - b.num(t)) / tc
    inner = b.num("7.08") * b.pow(w, b.num("0.354")) + (b.num("10.95") * om) * b.pow(
        w, b.num("0.456")
    )
    return [(gas(b) * tc) * inner]


def riedel_enthalpy(b: Backend, c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Riedel: h(tb) = 1.093 R tc tbr (ln(pc / 1 bar) - 1.013) / (0.930 - tbr)."""
    tc, pc = f(b, c, "tc"), f(b, c, "pc")
    tbr = b.num(x[0]) / tc
    ratio = (b.log(pc / b.num(BAR)) - b.num("1.013")) / (b.num("0.930") - tbr)
    return [(((b.num("1.093") * gas(b)) * tc) * tbr) * ratio]


def chen_enthalpy(b: Backend, c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Chen: h(tb) = R tc tbr (3.978 tbr - 3.958 + 1.555 ln(pc / 1 bar)) / (1.07 - tbr)."""
    tc, pc = f(b, c, "tc"), f(b, c, "pc")
    tbr = b.num(x[0]) / tc
    top = (b.num("3.978") * tbr - b.num("3.958")) + b.num("1.555") * b.log(pc / b.num(BAR))
    return [((gas(b) * tc) * tbr) * (top / (b.num("1.07") - tbr))]


# ---- joback -------------------------------------------------------------------------------


def offset(b: Backend, x: Sequence[float], add: str, unit: str) -> list[Num]:
    """Return (add + sum) * unit."""
    return [(b.num(add) + b.num(x[0])) * b.num(unit)]


def joback_tb(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Joback normal boiling point: 198 + sum, K."""
    return [b.num("198") + b.num(x[0])]


def joback_tm(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Joback melting point: 122.5 + sum, K."""
    return [b.num("122.5") + b.num(x[0])]


def joback_tc(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Joback tc = tb / (0.584 + 0.965 sum - sum^2)."""
    s = b.num(x[1])
    return [b.num(x[0]) / ((b.num("0.584") + b.num("0.965") * s) - s * s)]


def joback_pc(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Joback pc = (0.113 + 0.0032 atoms - sum)^-2 bar, in Pa."""
    d = (b.num("0.113") + b.num("0.0032") * b.num(x[0])) - b.num(x[1])
    return [b.num(BAR) / (d * d)]


def joback_vc(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Joback vc = 17.5 + sum cm^3/mol, in m^3/mol."""
    return offset(b, x, "17.5", "1e-6")


def joback_hf(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Joback enthalpy of formation (ideal gas, 298 K): 68.29 + sum kJ/mol, in J/mol."""
    return offset(b, x, "68.29", "1e3")


def joback_gf(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Joback Gibbs energy of formation: 53.88 + sum kJ/mol, in J/mol."""
    return offset(b, x, "53.88", "1e3")


def joback_hvap(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Joback enthalpy of vaporization at tb: 15.30 + sum kJ/mol, in J/mol."""
    return offset(b, x, "15.30", "1e3")


def joback_hfus(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Joback enthalpy of fusion: -0.88 + sum kJ/mol, in J/mol."""
    return offset(b, x, "-0.88", "1e3")


def joback_cp(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Joback ideal-gas cp in J/(mol K)."""
    s, tt = arr(b, c, "sums"), b.num(t)
    a0 = s[0] - b.num("37.93")
    a1 = s[1] + b.num("0.210")
    a2 = s[2] - b.num("3.91e-4")
    a3 = s[3] + b.num("2.06e-7")
    return [a0 + tt * (a1 + tt * (a2 + tt * a3))]


def joback_viscosity(b: Backend, c: Case, t: Num, _x: Sequence[float]) -> list[Num]:
    """Joback liquid viscosity: mw exp((sum_a - 597.82) / t + sum_b - 11.202), Pa s."""
    s, mw, tt = arr(b, c, "sums"), f(b, c, "mw"), b.num(t)
    return [mw * b.exp(((s[0] - b.num("597.82")) / tt + s[1]) - b.num("11.202"))]


# ---- lydersen and constantinou_gani -------------------------------------------------------


def lydersen_tc(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Lydersen tc = tb / (0.567 + sum - sum^2)."""
    s = b.num(x[1])
    return [b.num(x[0]) / ((b.num("0.567") + s) - s * s)]


def lydersen_pc(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Lydersen pc = mw / (0.34 + sum)^2 atm, in Pa."""
    d = b.num("0.34") + b.num(x[1])
    return [(b.num(ATM) * b.num(x[0])) / (d * d)]


def lydersen_vc(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Lydersen vc = 40 + sum cm^3/mol, in m^3/mol."""
    return offset(b, x, "40", "1e-6")


def cg_tc(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Constantinou-Gani tc = 181.128 ln(sum), K."""
    return [b.num("181.128") * b.log(b.num(x[0]))]


def cg_pc(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Constantinou-Gani pc = (sum + 0.10022)^-2 + 1.3705 bar, in Pa."""
    d = b.num(x[0]) + b.num("0.10022")
    return [(b.num(1.0) / (d * d) + b.num("1.3705")) * b.num(BAR)]


def cg_vc(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Constantinou-Gani vc = sum - 0.00435 m^3/kmol, in m^3/mol."""
    return [(b.num(x[0]) - b.num("0.00435")) * b.num("1e-3")]


def cg_tb(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Constantinou-Gani tb = 204.359 ln(sum), K."""
    return [b.num("204.359") * b.log(b.num(x[0]))]


def cg_tm(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Constantinou-Gani tm = 102.425 ln(sum), K."""
    return [b.num("102.425") * b.log(b.num(x[0]))]


def cg_omega(b: Backend, _c: Case, _t: Num, x: Sequence[float]) -> list[Num]:
    """Constantinou-Gani-O'Connell omega = 0.4085 ln(sum + 1.1507)^(1 / 0.5050)."""
    e = b.num(1.0) / b.num("0.5050")
    return [b.num("0.4085") * b.pow(b.log(b.num(x[0]) + b.num("1.1507")), e)]


FORMULAS: dict[str, Callable[[Backend, Case, Num, Sequence[float]], list[Num]]] = {
    fn.__name__: fn
    for fn in (
        antoine_pressure, antoine_temperature, wagner_pressure, wagner36_pressure, group_sum,
        lee_kesler_pressure, ambrose_walton_pressure, acentric_factor, lee_kesler_acentric,
        dippr_100, dippr_101, dippr_102, dippr_104, dippr_105, dippr_106, dippr_107,
        nasa7_cp_r, nasa7_h_rt, nasa7_s_r, nasa9_cp_r, nasa9_h_rt, nasa9_s_r, shomate_cp,
        shomate_enthalpy, shomate_entropy, rackett_volume, rackett_volume_ref, costald_volume,
        letsou_stiel_viscosity, chapman_enskog_viscosity, sato_riedel_conductivity,
        eucken_conductivity, eucken_modified_conductivity, watson_enthalpy, pitzer_enthalpy,
        riedel_enthalpy, chen_enthalpy, joback_tb, joback_tm, joback_tc, joback_pc, joback_vc,
        joback_hf, joback_gf, joback_hvap, joback_hfus, joback_cp, joback_viscosity,
        lydersen_tc, lydersen_pc, lydersen_vc, cg_tc, cg_pc, cg_vc, cg_tb, cg_tm, cg_omega,
    )
}

# The record forms of the loader: name, coefficient count, the formula and how the
# coefficients of a record map to the case fields of the formula.
RECORD_FORMS: dict[str, tuple[int, str]] = {
    "antoine": (3, "antoine_pressure"),
    "wagner25": (6, "wagner_pressure"),
    "wagner36": (6, "wagner36_pressure"),
    "dippr100": (5, "dippr_100"),
    "dippr101": (5, "dippr_101"),
    "dippr102": (4, "dippr_102"),
    "dippr104": (5, "dippr_104"),
    "dippr105": (4, "dippr_105"),
    "dippr106": (6, "dippr_106"),
    "dippr107": (5, "dippr_107"),
    "nasa7": (7, "nasa7_cp_r"),
    "shomate": (8, "shomate_cp"),
}


def record_case(form: str, coef: Sequence[float]) -> Case:
    """Return the case fields of a formula from the coefficients of a record."""
    if form == "antoine":
        return {"a": [coef[0]], "b": [coef[1]], "c": [coef[2]]}
    if form in ("wagner25", "wagner36"):
        return {"coef": list(coef[:4]), "tc": [coef[4]], "pc": [coef[5]]}
    if form == "dippr106":
        return {"c": list(coef[:5]), "tc": [coef[5]]}
    if form == "nasa7":
        return {"a": list(coef)}
    return {"c": list(coef)}
