"""Write tests/fixtures/{cases.tsv, records.tsv, values.tsv, values_f32.tsv, MANIFEST}.

Run from the repository root with the oracle environment (mpmath and numpy):

    nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Route O: the formulas of `formulas.py` in mpmath at 60 digits, rounded to float64.
Route S: a second path at 120 digits that does not use the operation order of route O: an
  inverse round trip (Antoine, the Lee-Kesler acentric factor), a quadrature of cp for h and s
  and the derivative of h for cp (NASA, Shomate), power sums against Horner forms, and
  exp-log forms against power and product forms. The generator stops when it disagrees.
  Route S checks the evaluation; it cannot check a recalled constant of a method.
Mirror: the same formulas in numpy float64 in the operation order of the module docs; it sets
  the tolerance factor k of each key and type. The oracle value decides an error row: not
  finite, below the smallest normal magnitude of the type (and not 0), or less than 0 for a
  function with a positive result, gives a NoValue row; a result that underflows to 0 in
  float64 is the value 0. The mirror must agree.
Every input number is rounded to float32 first, so both types read the same cases.
All coefficients are invented test inputs, not property data.
"""

from __future__ import annotations

import argparse
import hashlib
import math
import pathlib
import platform
import sys
from typing import TYPE_CHECKING

import mpmath
import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import formulas as fm

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
FIX = ROOT / "tests" / "fixtures"
EPS = {"64": 2.0**-52, "32": 2.0**-23}
TINY = {"64": 2.0**-1022, "32": 2.0**-126}
O_DPS = 60
S_DPS = 120
S_TOL = 1e-40
NAN = math.nan
INF = math.inf

# Functions with a positive result: a result less than 0 is NoValue (crate: value_positive).
POSITIVE = {
    "antoine_pressure", "wagner_pressure", "wagner36_pressure", "lee_kesler_pressure",
    "ambrose_walton_pressure", "dippr_101", "rackett_volume", "rackett_volume_ref",
    "costald_volume", "letsou_stiel_viscosity", "chapman_enskog_viscosity",
    "sato_riedel_conductivity", "eucken_conductivity", "eucken_modified_conductivity",
    "watson_enthalpy", "pitzer_enthalpy", "riedel_enthalpy", "chen_enthalpy", "joback_tb",
    "joback_tm", "joback_tc", "joback_pc", "joback_vc", "joback_hvap", "joback_viscosity",
    "lydersen_tc", "lydersen_pc", "lydersen_vc", "cg_tc", "cg_pc", "cg_vc", "cg_tb", "cg_tm",
    "cg_omega",
}
# Keys with the relative scale |o|; the other keys use max(|o|, 1).
RELATIVE = POSITIVE | {"dippr_102", "dippr_105", "dippr_106", "parse_record"}

Spec = tuple[str, int, float | None, list[float], str | None]


def f32(v: float) -> float:
    """Round to the nearest float32 value (as a Python float)."""
    return float(np.float32(v))


def vec(*vals: float) -> list[float]:
    """Return the float32 values of `vals`."""
    return [f32(v) for v in vals]


CASES: dict[int, fm.Case] = {}
SPECS: list[Spec] = []
RECORDS: dict[int, str] = {}
RECORD_FORM: dict[int, str] = {}
NEXT = [1]


def case(**fields: list[float]) -> int:
    """Add a case with the next free id; field values are rounded to float32."""
    cid = NEXT[0]
    NEXT[0] += 1
    CASES[cid] = {k: [f32(v) for v in vals] for k, vals in fields.items()}
    return cid


def rows(fn: str, cid: int, ts: Sequence[float | None], xs: Sequence[list[float]]) -> None:
    """Add a value spec for each temperature and extra-argument list."""
    SPECS.extend(
        (fn, cid, None if t is None else f32(t), vec(*x), None) for t in ts for x in xs
    )


def err(fn: str, cid: int, t: float | None, x: list[float], code: str) -> None:
    """Add an error spec."""
    SPECS.append((fn, cid, None if t is None else f32(t), vec(*x), code))


# A signature: (argument name, source, rule). Source: a case field, "t", or "x0"/"x1".
# Rules: finite, positive, nonneg, array (each entry finite), counts, values.
Sig = list[tuple[str, str, str]]
BAD = {"finite": [NAN, INF], "positive": [0.0, -1.0, NAN, INF], "nonneg": [-1.0, NAN]}


def bad_args(fn: str, sig: Sig, good: fm.Case, t: float | None, x: list[float]) -> None:
    """Add one error row for each bad value of each argument (all others good)."""
    for name, src, rule in sig:
        code = f"InvalidInput:{name}"
        if rule == "array":
            for pos, v in ((0, NAN), (-1, INF)):
                arr = list(good[src])
                arr[pos] = v
                err(fn, case(**{**good, src: arr}), t, x, code)
            continue
        if rule in ("counts", "values"):
            continue
        for v in BAD[rule]:
            if src == "t":
                err(fn, case(**good), v, x, code)
            elif src.startswith("x"):
                xx = list(x)
                xx[int(src[1:])] = v
                err(fn, case(**good), t, xx, code)
            else:
                err(fn, case(**{**good, src: [v]}), t, x, code)


def family(fn: str, sig: Sig, good: fm.Case, ts: Sequence[float | None],
           xs: Sequence[list[float]]) -> int:
    """Add a good case with its value rows and the error rows of every argument."""
    cid = case(**good)
    rows(fn, cid, ts, xs)
    bad_args(fn, sig, good, ts[0], xs[0])
    return cid


# ---- the cases ----------------------------------------------------------------------------

T_SWEEP = [200.0, 250.0, 298.15, 350.0, 400.0, 500.0, 650.0]


def vapor_cases() -> None:
    """Antoine and Wagner (seed)."""
    sig: Sig = [("a", "a", "finite"), ("b", "b", "finite"), ("c", "c", "finite"),
                ("t", "t", "finite")]
    good = {"a": [4.5], "b": [1500.0], "c": [-60.0]}
    family("antoine_pressure", sig, good, T_SWEEP, [[]])
    rows("antoine_pressure", case(a=[9.25], b=[2200.0], c=[0.0]), [150.0, 300.0, 900.0], [[]])
    rows("antoine_pressure", case(a=[40.0], b=[1.0], c=[0.0]), [300.0], [[]])
    rows("antoine_pressure", case(**good), [60.5, 61.0, 60.0078125, 64.75], [[]])
    rows("antoine_pressure", case(a=[3.0], b=[-200.0], c=[25.0]), [-20.0, 0.0, 30.0], [[]])
    for t in (60.0, 50.0, -100.0):
        err("antoine_pressure", case(**good), t, [], "InvalidInput:t")
    sig_t: Sig = [("a", "a", "finite"), ("b", "b", "finite"), ("c", "c", "finite"),
                  ("p", "x0", "positive")]
    ps = [[1e-3], [1.0], [1e3], [3.0e4], [1e5], [1e7]]
    family("antoine_temperature", sig_t, good, [None], ps)
    rows("antoine_temperature", case(a=[9.25], b=[2200.0], c=[0.0]), [None], ps)
    rows("antoine_temperature", case(a=[4.5], b=[1500.0], c=[273.15]), [None], ps[:4])
    rows("antoine_temperature", case(**good), [None], [[2.0e5], [1e30]])
    wag = {"coef": [-7.8, 1.6, -2.1, -2.9], "tc": [560.0], "pc": [4.5e6]}
    sigw: Sig = [("coef", "coef", "array"), ("tc", "tc", "positive"),
                 ("pc", "pc", "positive"), ("t", "t", "positive")]
    hard_t = [559.99, 559.9999, 560.0, 100.0, 40.0]
    for fn in ("wagner_pressure", "wagner36_pressure"):
        family(fn, sigw, wag, [300.0, 200.0, 400.0, 500.0, 550.0, *hard_t], [[]])
        rows(fn, case(coef=[-6.5, 0.9, -1.2, -4.1], tc=[190.5], pc=[4.6e6]),
             [91.0, 120.0, 150.0, 190.0, 190.5], [[]])
        rows(fn, case(coef=[-8.5, 2.0, -4.0, -3.0], tc=[850.0], pc=[1.2e6]),
             [10.0, 300.0, 849.0], [[]])
        for t in (560.5, 1000.0):
            err(fn, case(**wag), t, [], "InvalidInput:t")


def group_cases() -> None:
    """group_sum (seed)."""
    fn = "group_sum"
    for counts, values in (
        ([2.0, 1.0], [0.0141, 0.0189]),
        ([1.0, 4.0, 0.0, 2.0], [23.58, 22.88, -25.0, 18.25]),
        ([3.0], [-0.5]),
        ([], []),
        ([1e6, 1e6], [1.0, -1.0]),
        ([0.5, 2.5, 7.0], [1.25e-3, -3.5e-2, 6.0e-1]),
        ([1.0, 1.0, 1.0], [1e30, -1e30, 1.0]),
    ):
        rows(fn, case(counts=counts, values=values), [None], [[]])
    for counts, values, name in (
        ([1.0, -1.0], [1.0, 1.0], "counts"),
        ([1.0, NAN], [1.0, 1.0], "counts"),
        ([INF], [1.0], "counts"),
        ([1.0, 1.0], [1.0], "values"),
        ([1.0], [1.0, 2.0], "values"),
        ([1.0, 1.0], [1.0, NAN], "values"),
        ([1.0], [-INF], "values"),
    ):
        err(fn, case(counts=counts, values=values), None, [], f"InvalidInput:{name}")
    rows(fn, case(counts=[1.0, 1.0], values=[3e38, 3e38]), [None], [[]])


def vapor_cs_cases() -> None:
    """Lee-Kesler, Ambrose-Walton, acentric factor."""
    sig: Sig = [("tc", "tc", "positive"), ("pc", "pc", "positive"),
                ("omega", "omega", "finite"), ("t", "t", "positive")]
    good = {"tc": [560.0], "pc": [4.5e6], "omega": [0.25]}
    for fn in ("lee_kesler_pressure", "ambrose_walton_pressure"):
        family(fn, sig, good, [300.0, 200.0, 392.0, 450.0, 520.0, 559.999, 560.0], [[]])
        rows(fn, case(tc=[190.5], pc=[4.6e6], omega=[0.0]), [91.0, 133.35, 180.0], [[]])
        rows(fn, case(tc=[750.0], pc=[1.5e6], omega=[0.9]), [300.0, 525.0, 740.0], [[]])
        rows(fn, case(tc=[33.0], pc=[1.3e6], omega=[-0.2]), [14.0, 23.1, 30.0], [[]])
        rows(fn, case(tc=[900.0], pc=[1.0e6], omega=[1.5]), [60.0, 90.0], [[]])
        err(fn, case(**good), 560.25, [], "InvalidInput:t")
    sig_a: Sig = [("pc", "pc", "positive"), ("psat", "x0", "positive")]
    family("acentric_factor", sig_a, {"pc": [4.5e6]},
           [None], [[4.5e5], [1.0e5], [2.5e5], [4.5e6], [9.0e6], [1e-30]])
    sig_k: Sig = [("tc", "tc", "positive"), ("pc", "pc", "positive"), ("tb", "x0", "positive")]
    family("lee_kesler_acentric", sig_k, {"tc": [560.0], "pc": [4.5e6]},
           [None], [[350.0], [200.0], [400.0], [500.0], [540.0]])
    rows("lee_kesler_acentric", case(tc=[190.5], pc=[4.6e6]), [None], [[111.6]])
    rows("lee_kesler_acentric", case(tc=[750.0], pc=[1.2e6]), [None], [[600.0], [700.0]])
    for tb in (560.0, 600.0):
        err("lee_kesler_acentric", case(tc=[560.0], pc=[4.5e6]), None, [tb], "InvalidInput:tb")


def dippr_cases() -> None:
    """Add the DIPPR equation forms."""
    sig: Sig = [("c", "c", "array"), ("t", "t", "positive")]
    ts = [150.0, 273.15, 300.0, 450.0, 800.0, 1500.0]
    family("dippr_100", sig, {"c": [276370.0, -2090.1, 8.125, -0.014116, 9.3701e-6]}, ts, [[]])
    rows("dippr_100", case(c=[1.0, 0.0, 0.0, 0.0, 0.0]), [300.0], [[]])
    rows("dippr_100", case(c=[1e5, -500.0, 0.75, 0.0, 0.0]), [100.0, 333.3333, 2000.0], [[]])
    family("dippr_101", sig, {"c": [73.6, -7258.0, -7.3, 4.2e-6, 2.0]},
           [180.0, 273.16, 373.0, 500.0, 640.0], [[]])
    rows("dippr_101", case(c=[-52.0, 3700.0, 5.9, -5.0e-22, 10.0]), [200.0, 300.0, 400.0],
         [[]])
    rows("dippr_101", case(c=[150.0, -2.0e4, -20.0, 1.0e-5, 2.0]), [20.0, 1000.0], [[]])
    family("dippr_102", sig, {"c": [1.7e-6, 0.46, 290.0, 0.0]},
           [100.0, 273.15, 500.0, 1000.0], [[]])
    rows("dippr_102", case(c=[6.2e-4, 0.25, 1500.0, -2.5e5]), [150.0, 300.0, 900.0], [[]])
    rows("dippr_102", case(c=[2.0e-7, 0.7, -50.0, 0.0]), [100.0, 400.0], [[]])
    family("dippr_104", sig, {"c": [0.06, -45.0, -2.4e7, -2.1e22, 7.0e23]},
           [200.0, 300.0, 600.0], [[]])
    rows("dippr_104", case(c=[0.1, 0.0, 0.0, 0.0, 1e20]), [10.0, 50.0], [[]])
    sig5: Sig = [("c", "c", "array"), ("t", "t", "positive")]
    good5 = {"c": [1.8, 0.27, 560.0, 0.28]}
    family("dippr_105", sig5, good5, [150.0, 300.0, 450.0, 559.0, 560.0], [[]])
    rows("dippr_105", case(c=[5.4, 0.3, 647.0, 0.081]), [273.16, 373.0, 646.9], [[]])
    for cc in ([1.8, 0.0, 560.0, 0.28], [1.8, -0.27, 560.0, 0.28], [1.8, 0.27, 0.0, 0.28]):
        err("dippr_105", case(c=cc), 300.0, [], "InvalidInput:c")
    err("dippr_105", case(**good5), 561.0, [], "InvalidInput:t")
    sig6: Sig = [("c", "c", "array"), ("tc", "tc", "positive"), ("t", "t", "positive")]
    good6 = {"c": [5.2e7, 0.38, 0.0, 0.0, 0.0], "tc": [560.0]}
    family("dippr_106", sig6, good6, [150.0, 300.0, 500.0, 559.99, 560.0], [[]])
    rows("dippr_106", case(c=[0.07, 1.25, -0.3, 0.1, -0.02], tc=[190.5]),
         [91.0, 150.0, 190.4], [[]])
    err("dippr_106", case(**good6), 560.5, [], "InvalidInput:t")
    good7 = {"c": [33363.0, 26790.0, 2610.5, 8896.0, 1169.0]}
    family("dippr_107", sig, good7, [100.0, 298.15, 500.0, 1000.0, 1500.0, 5.0], [[]])
    rows("dippr_107", case(c=[29.1, 8.8, 3000.0, -1.2, 1500.0]), [50.0, 300.0, 3000.0], [[]])
    for cc in ([1.0, 1.0, 0.0, 1.0, 1.0], [1.0, 1.0, 1.0, 1.0, -1.0]):
        err("dippr_107", case(c=cc), 300.0, [], "InvalidInput:c")


NASA7 = [3.5, 1.2e-3, -4.0e-6, 6.5e-9, -2.9e-12, -1.4e4, 3.1]
NASA7B = [4.2, -2.1e-3, 6.6e-6, -6.0e-9, 2.0e-12, -3.0e4, -0.85]
NASA9 = [2.2e4, -387.0, 8.0, -0.003, 1.5e-6, -3.0e-10, 2.0e-14, 1.1e4, -15.0]
SHOMATE = [30.09, 6.83, 6.79, -2.53, 0.082, -250.9, 223.4, -241.8]


def nasa_cases() -> None:
    """Add the NASA 7-term and 9-term polynomials and the Shomate form."""
    sig_a: Sig = [("a", "a", "array"), ("t", "t", "positive")]
    sig_c: Sig = [("c", "c", "array"), ("t", "t", "positive")]
    ts = [200.0, 298.15, 500.0, 1000.0, 1500.0, 3000.0]
    for fn in ("nasa7_cp_r", "nasa7_h_rt", "nasa7_s_r"):
        family(fn, sig_a, {"a": NASA7}, ts, [[]])
        rows(fn, case(a=NASA7B), [100.0, 300.0, 1000.0], [[]])
        rows(fn, case(a=[2.5, 0.0, 0.0, 0.0, 0.0, -745.375, 4.37967]), [10.0, 298.15, 6000.0],
             [[]])
    for fn in ("nasa9_cp_r", "nasa9_h_rt", "nasa9_s_r"):
        family(fn, sig_a, {"a": NASA9}, [200.0, 298.15, 1000.0, 6000.0, 20000.0], [[]])
        rows(fn, case(a=[0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 0.0, 2.5e4, 5.0]), [50.0, 1000.0], [[]])
    for fn in ("shomate_cp", "shomate_enthalpy", "shomate_entropy"):
        family(fn, sig_c, {"c": SHOMATE}, [298.0, 500.0, 1000.0, 1700.0, 6000.0], [[]])
        rows(fn, case(c=[25.0, 0.0, 0.0, 0.0, 0.0, -8.0, 210.0, -0.5]), [100.0, 298.15], [[]])


def density_cases() -> None:
    """Rackett and COSTALD."""
    sig: Sig = [("tc", "tc", "positive"), ("pc", "pc", "positive"), ("zra", "zra", "positive"),
                ("t", "t", "positive")]
    good = {"tc": [560.0], "pc": [4.5e6], "zra": [0.27]}
    family("rackett_volume", sig, good, [100.0, 298.15, 400.0, 500.0, 559.999, 560.0], [[]])
    rows("rackett_volume", case(tc=[647.0], pc=[2.2e7], zra=[0.234]), [273.16, 600.0], [[]])
    err("rackett_volume", case(**good), 561.0, [], "InvalidInput:t")
    sig_r: Sig = [("tc", "tc", "positive"), ("zra", "zra", "positive"),
                  ("t_ref", "t_ref", "positive"), ("v_ref", "v_ref", "positive"),
                  ("t", "t", "positive")]
    good_r = {"tc": [560.0], "zra": [0.27], "t_ref": [298.0], "v_ref": [1.1e-4]}
    family("rackett_volume_ref", sig_r, good_r, [150.0, 298.0, 400.0, 550.0, 560.0], [[]])
    rows("rackett_volume_ref", case(tc=[560.0], zra=[0.27], t_ref=[560.0], v_ref=[3.0e-4]),
         [300.0, 560.0], [[]])
    err("rackett_volume_ref", case(**{**good_r, "t_ref": [561.0]}), 300.0, [],
        "InvalidInput:t_ref")
    err("rackett_volume_ref", case(**good_r), 561.0, [], "InvalidInput:t")
    sig_c: Sig = [("tc", "tc", "positive"), ("v_star", "v_star", "positive"),
                  ("omega", "omega", "finite"), ("t", "t", "positive")]
    good_c = {"tc": [560.0], "v_star": [3.1e-4], "omega": [0.25]}
    family("costald_volume", sig_c, good_c, [140.0, 200.0, 300.0, 450.0, 532.0], [[]])
    rows("costald_volume", case(tc=[190.5], v_star=[9.9e-5], omega=[0.0]), [91.0, 150.0], [[]])
    rows("costald_volume", case(tc=[750.0], v_star=[8.0e-4], omega=[0.7]), [300.0, 700.0],
         [[]])
    for t in (139.0, 533.0, 600.0):
        err("costald_volume", case(**good_c), t, [], "InvalidInput:t")


def transport_cases() -> None:
    """Letsou-Stiel, Chapman-Enskog, Sato-Riedel, Eucken."""
    sig: Sig = [("tc", "tc", "positive"), ("pc", "pc", "positive"),
                ("omega", "omega", "finite"), ("mw", "mw", "positive"), ("t", "t", "positive")]
    good = {"tc": [560.0], "pc": [4.5e6], "omega": [0.25], "mw": [72.0]}
    family("letsou_stiel_viscosity", sig, good, [430.0, 470.0, 500.0, 540.0, 550.0], [[]])
    rows("letsou_stiel_viscosity", case(tc=[750.0], pc=[1.5e6], omega=[0.6], mw=[170.0]),
         [570.0, 650.0, 730.0], [[]])
    rows("letsou_stiel_viscosity", case(**good), [1500.0], [[]])
    sig_g: Sig = [("mw", "mw", "positive"), ("sigma", "sigma", "positive"),
                  ("eps_k", "eps_k", "positive"), ("t", "t", "positive")]
    family("chapman_enskog_viscosity", sig_g, {"mw": [28.0], "sigma": [3.8], "eps_k": [71.0]},
           [50.0, 100.0, 300.0, 1000.0, 3000.0], [[]])
    rows("chapman_enskog_viscosity", case(mw=[2.0], sigma=[2.9], eps_k=[59.7]), [10.0, 300.0],
         [[]])
    rows("chapman_enskog_viscosity", case(mw=[352.0], sigma=[5.9], eps_k=[600.0]),
         [300.0, 1e4], [[]])
    sig_s: Sig = [("tc", "tc", "positive"), ("tb", "tb", "positive"), ("mw", "mw", "positive"),
                  ("t", "t", "positive")]
    good_s = {"tc": [560.0], "tb": [350.0], "mw": [72.0]}
    family("sato_riedel_conductivity", sig_s, good_s, [150.0, 298.15, 350.0, 500.0, 560.0],
           [[]])
    err("sato_riedel_conductivity", case(**{**good_s, "tb": [560.0]}), 300.0, [],
        "InvalidInput:tb")
    err("sato_riedel_conductivity", case(**good_s), 560.5, [], "InvalidInput:t")
    sig_e: Sig = [("mw", "mw", "positive"), ("cv", "x0", "positive"), ("eta", "x1", "positive")]
    for fn in ("eucken_conductivity", "eucken_modified_conductivity"):
        family(fn, sig_e, {"mw": [28.0]}, [None],
               [[20.8, 1.8e-5], [12.5, 2.0e-5], [60.0, 8.0e-6], [200.0, 1.0e-4]])
        rows(fn, case(mw=[2.0]), [None], [[20.5, 8.9e-6]])


def vaporization_cases() -> None:
    """Watson, Pitzer, Riedel, Chen."""
    sig_w: Sig = [("tc", "tc", "positive"), ("t_ref", "t_ref", "positive"),
                  ("h_ref", "h_ref", "positive"), ("n", "n", "positive"), ("t", "t", "positive")]
    good_w = {"tc": [560.0], "t_ref": [350.0], "h_ref": [3.0e4], "n": [0.38]}
    family("watson_enthalpy", sig_w, good_w, [150.0, 300.0, 350.0, 500.0, 559.99, 560.0], [[]])
    rows("watson_enthalpy", case(tc=[647.0], t_ref=[373.0], h_ref=[4.07e4], n=[0.375]),
         [273.16, 600.0], [[]])
    err("watson_enthalpy", case(**{**good_w, "t_ref": [560.0]}), 300.0, [],
        "InvalidInput:t_ref")
    err("watson_enthalpy", case(**good_w), 561.0, [], "InvalidInput:t")
    sig_p: Sig = [("tc", "tc", "positive"), ("omega", "omega", "finite"), ("t", "t", "positive")]
    good_p = {"tc": [560.0], "omega": [0.25]}
    family("pitzer_enthalpy", sig_p, good_p, [350.0, 400.0, 500.0, 559.0, 560.0], [[]])
    rows("pitzer_enthalpy", case(tc=[647.0], omega=[0.344]), [400.0, 600.0], [[]])
    rows("pitzer_enthalpy", case(tc=[560.0], omega=[-0.7]), [300.0, 500.0], [[]])
    err("pitzer_enthalpy", case(**good_p), 561.0, [], "InvalidInput:t")
    sig_r: Sig = [("tc", "tc", "positive"), ("pc", "pc", "positive"), ("tb", "x0", "positive")]
    for fn in ("riedel_enthalpy", "chen_enthalpy"):
        family(fn, sig_r, {"tc": [560.0], "pc": [4.5e6]}, [None],
               [[350.0], [200.0], [420.0], [500.0]])
        rows(fn, case(tc=[647.0], pc=[2.2e7]), [None], [[373.0]])
        rows(fn, case(tc=[190.5], pc=[4.6e6]), [None], [[111.6]])
        rows(fn, case(tc=[560.0], pc=[4.5e6]), [None], [[535.0], [550.0], [599.0 / 1.07]])
        err(fn, case(tc=[560.0], pc=[4.5e6]), None, [560.0], "InvalidInput:tb")


def joback_cases() -> None:
    """Joback with summed group contributions (invented sums)."""
    sig1: Sig = [("sum", "x0", "finite")]
    sums = [[0.0], [-50.0], [120.5], [431.6], [-0.25]]
    for fn, extra in (
        ("joback_tb", [[-198.0], [-300.0]]),
        ("joback_tm", [[-122.5], [-200.0]]),
        ("joback_vc", [[-17.5], [250.0]]),
        ("joback_hf", [[-500.0]]),
        ("joback_gf", [[-400.0]]),
        ("joback_hvap", [[-20.0]]),
        ("joback_hfus", [[12.0]]),
    ):
        family(fn, sig1, {}, [None], sums + extra)
    sig_tc: Sig = [("tb", "x0", "positive"), ("sum", "x1", "finite")]
    family("joback_tc", sig_tc, {}, [None],
           [[350.0, 0.25], [350.0, 0.0], [450.0, 0.5], [300.0, -0.4], [400.0, 1.2],
            [400.0, 2.0]])
    sig_pc: Sig = [("atoms", "x0", "positive"), ("sum", "x1", "finite")]
    family("joback_pc", sig_pc, {}, [None],
           [[17.0, 0.0], [17.0, 0.05], [8.0, -0.02], [30.0, 0.15]])
    sig_cp: Sig = [("sums", "sums", "array"), ("t", "t", "positive")]
    family("joback_cp", sig_cp, {"sums": [18.0, 0.21, -1.2e-4, 1.5e-8]},
           [200.0, 298.15, 500.0, 1000.0], [[]])
    rows("joback_cp", case(sums=[-5.0, 0.4, -2.0e-4, 4.0e-8]), [300.0, 1000.0], [[]])
    sig_v: Sig = [("mw", "mw", "positive"), ("sums", "sums", "array"), ("t", "t", "positive")]
    family("joback_viscosity", sig_v, {"mw": [72.0], "sums": [900.0, 5.0]},
           [200.0, 298.15, 350.0, 500.0], [[]])
    rows("joback_viscosity", case(mw=[72.0], sums=[5000.0, 1.0]), [20.0], [[]])


def group_method_cases() -> None:
    """Lydersen and Constantinou-Gani with summed contributions (invented sums)."""
    family("lydersen_tc", [("tb", "x0", "positive"), ("sum", "x1", "finite")], {}, [None],
           [[350.0, 0.08], [350.0, 0.0], [450.0, 0.2], [300.0, -0.3], [400.0, 1.2]])
    family("lydersen_pc", [("mw", "x0", "positive"), ("sum", "x1", "finite")], {}, [None],
           [[72.0, 1.0], [72.0, 0.0], [150.0, 2.5], [16.0, 0.228]])
    family("lydersen_vc", [("sum", "x0", "finite")], {}, [None],
           [[250.0], [0.0], [-40.0], [-60.0], [1000.0]])
    pos: Sig = [("sum", "x0", "positive")]
    family("cg_tc", pos, {}, [None], [[20.0], [1.0], [0.5], [150.0], [1e30]])
    family("cg_tb", pos, {}, [None], [[5.0], [1.0], [0.9], [40.0]])
    family("cg_tm", pos, {}, [None], [[10.0], [1.0], [0.2], [300.0]])
    family("cg_omega", pos, {}, [None], [[1.0], [0.05], [3.0], [10.0], [1e-30]])
    fin: Sig = [("sum", "x0", "finite")]
    family("cg_pc", fin, {}, [None], [[0.1], [0.02], [0.5], [-3.0]])
    family("cg_vc", fin, {}, [None], [[0.25], [0.004], [1.5]])


RECORD_LINES: list[tuple[str, str, str, str, str, float, float, list[float]]] = [
    ("test-liquid-a", "", "", "psat Pa", "antoine", 200.0, 600.0, [4.5, 1500.0, -60.0]),
    ("test-liquid-b", "AAAAAAAAAAAAAA-BBBBBBBBBB-N", "1234", "psat Pa", "wagner25", 100.0,
     560.0, [-7.8, 1.6, -2.1, -2.9, 560.0, 4.5e6]),
    ("test-liquid-b", "AAAAAAAAAAAAAA-BBBBBBBBBB-N", "1234", "psat Pa", "wagner36", 100.0,
     560.0, [-7.8, 1.6, -2.1, -2.9, 560.0, 4.5e6]),
    ("test gas c", "", "987654321", "cp J/(kmol K)", "dippr100", 150.0, 1500.0,
     [276370.0, -2090.1, 8.125, -0.014116, 9.3701e-6]),
    ("test-d", "", "", "psat Pa", "dippr101", 180.0, 640.0, [73.6, -7258.0, -7.3, 4.2e-6, 2.0]),
    ("test-e", "", "", "eta Pa s", "dippr102", 100.0, 1000.0, [1.7e-6, 0.46, 290.0, 0.0]),
    ("test-f", "", "", "B m3/kmol", "dippr104", 200.0, 600.0,
     [0.06, -45.0, -2.4e7, -2.1e22, 7.0e23]),
    ("test-g", "", "", "rho kmol/m3", "dippr105", 150.0, 560.0, [1.8, 0.27, 560.0, 0.28]),
    ("test-h", "", "", "hvap J/kmol", "dippr106", 150.0, 560.0,
     [5.2e7, 0.38, 0.0, 0.0, 0.0, 560.0]),
    ("test-i", "", "", "cp J/(kmol K)", "dippr107", 100.0, 1500.0,
     [33363.0, 26790.0, 2610.5, 8896.0, 1169.0]),
    ("test-j", "", "", "cp/R", "nasa7", 200.0, 1000.0, NASA7),
    ("test-k", "", "", "cp J/(mol K)", "shomate", 298.0, 1700.0, SHOMATE),
]
RECORD_ERRORS: list[tuple[str, str]] = [
    ("only;three;fields", "fields"),
    ("a;;;p;antoine;200;600;4.5 1500 -60;extra", "fields"),
    ("  ;;;p;antoine;200;600;4.5 1500 -60", "name"),
    ("x;AAAAAAAAAAAAAA-BBBBBBBBBB;;p;antoine;200;600;4.5 1500 -60", "inchikey"),
    ("x;aaaaaaaaaaaaaa-BBBBBBBBBB-N;;p;antoine;200;600;4.5 1500 -60", "inchikey"),
    ("x;;0;p;antoine;200;600;4.5 1500 -60", "cid"),
    ("x;;12a;p;antoine;200;600;4.5 1500 -60", "cid"),
    ("x;;;p;dippr103;200;600;4.5 1500 -60", "form"),
    ("x;;;p;antoine;-1;600;4.5 1500 -60", "tmin"),
    ("x;;;p;antoine;abc;600;4.5 1500 -60", "tmin"),
    ("x;;;p;antoine;200;200;4.5 1500 -60", "tmax"),
    ("x;;;p;antoine;200;inf;4.5 1500 -60", "tmax"),
    ("x;;;p;antoine;200;600;4.5 1500", "coefficients"),
    ("x;;;p;antoine;200;600;4.5 1500 -60 1", "coefficients"),
    ("x;;;p;antoine;200;600;4.5 NaN -60", "coefficients"),
    ("x;;;p;antoine;200;600;4.5 1500 x", "coefficients"),
]


def record_text(rec: tuple[str, str, str, str, str, float, float, list[float]]) -> str:
    """Return the line of a record (every number in a form that reads back exactly)."""
    name, key, cid, prop, form, tmin, tmax, coef = rec
    nums = " ".join(repr(f32(v)) for v in coef)
    return f"{name};{key};{cid};{prop};{form};{f32(tmin)!r};{f32(tmax)!r};{nums}"


def loader_cases() -> None:
    """Add the records of the loader: rows of record_eval and parse_record, error rows."""
    for rec in RECORD_LINES:
        cid = case(record=[float(NEXT[0])])
        RECORDS[cid] = record_text(rec)
        RECORD_FORM[cid] = rec[4]
        tmin, tmax = f32(rec[5]), f32(rec[6])
        mid = f32((tmin + tmax) / 2)
        rows("record_eval", cid, [tmin, mid, tmax], [[]])
        rows("parse_record", cid, [None], [[]])
        err("record_eval", cid, f32(tmin - 1.0), [], "InvalidInput:t")
        err("record_eval", cid, f32(tmax + 1.0), [], "InvalidInput:t")
    for line, name in RECORD_ERRORS:
        cid = case(record=[float(NEXT[0])])
        RECORDS[cid] = line
        err("parse_record", cid, None, [], f"InvalidInput:{name}")


# ---- route S ------------------------------------------------------------------------------


def mp_case(c: fm.Case) -> dict[str, list[fm.Num]]:
    """Return the case with mpf values."""
    return {k: [mpmath.mpf(v) for v in vals] for k, vals in c.items()}


def pw(v: fm.Num, e: fm.Num) -> fm.Num:
    """Return v^e as exp(e ln v) (0 for v = 0)."""
    return mpmath.mpf(0) if v == 0 else mpmath.exp(e * mpmath.log(v))


def quad_h(fn: str, c: fm.Case, t: fm.Num, t0: fm.Num) -> fm.Num:
    """Return the h of `fn` at t from h at t0 plus the quadrature of cp."""
    mp = fm.Mp()
    if fn.startswith("nasa"):
        cp = fm.FORMULAS[fn[:5] + "_cp_r"]
        h0 = fm.FORMULAS[fn](mp, c, t0, [])[0] * t0
        return (h0 + mpmath.quad(lambda u: cp(mp, c, u, [])[0], [t0, t])) / t
    h0 = fm.shomate_enthalpy(mp, c, t0, [])[0]
    return h0 + mpmath.quad(lambda u: fm.shomate_cp(mp, c, u, [])[0], [t0, t]) / 1000


def quad_s(fn: str, c: fm.Case, t: fm.Num, t0: fm.Num) -> fm.Num:
    """Return the s of `fn` at t from s at t0 plus the quadrature of cp / t."""
    mp = fm.Mp()
    cp = fm.FORMULAS[fn[:5] + "_cp_r"] if fn.startswith("nasa") else fm.shomate_cp
    s0 = fm.FORMULAS[fn](mp, c, t0, [])[0]
    return s0 + mpmath.quad(lambda u: cp(mp, c, u, [])[0] / u, [t0, t])


def cp_by_diff(fn: str, c: fm.Case, t: fm.Num) -> fm.Num:
    """Return cp as the derivative of h (NASA: d(h/RT * t)/dt; Shomate: 1000 dH/dt)."""
    mp = fm.Mp()
    if fn.startswith("nasa"):
        h = fm.FORMULAS[fn[:5] + "_h_rt"]
        return mpmath.diff(lambda u: h(mp, c, u, [])[0] * u, t)
    return 1000 * mpmath.diff(lambda u: fm.shomate_enthalpy(mp, c, u, [])[0], t)


def s_poly(fn: str, m: dict[str, list[fm.Num]], t: fm.Num) -> fm.Num:
    """Power-sum forms of the polynomials."""
    if fn == "dippr_100":
        return mpmath.fsum(k * t**i for i, k in enumerate(m["c"]))
    if fn == "dippr_104":
        k = m["c"]
        return mpmath.fsum([k[0], k[1] / t, k[2] * t**-3, k[3] * t**-8, k[4] * t**-9])
    s = m["sums"]
    co = [s[0] - mpmath.mpf("37.93"), s[1] + mpmath.mpf("0.210"),
          s[2] - mpmath.mpf("3.91e-4"), s[3] + mpmath.mpf("2.06e-7")]
    return mpmath.fsum(k * t**i for i, k in enumerate(co))


def s_vapor(fn: str, m: dict[str, list[fm.Num]], t: fm.Num, x: Sequence[fm.Num]) -> fm.Num:
    """Second forms of the vapor pressure functions."""
    if fn in ("wagner_pressure", "wagner36_pressure"):
        e3, e4 = (2.5, 5) if fn == "wagner_pressure" else (3, 6)
        a, tc, pc = m["coef"], m["tc"][0], m["pc"][0]
        tau = 1 - t / tc
        terms = [a[0] * tau, a[1] * pw(tau, 1.5), a[2] * pw(tau, e3), a[3] * pw(tau, e4)]
        return pc * mpmath.exp(mpmath.fsum(terms) / (t / tc))
    if fn == "acentric_factor":
        return -(mpmath.ln(x[0]) - mpmath.ln(m["pc"][0])) / mpmath.ln(10) - 1
    tc, pc, om = m["tc"][0], m["pc"][0], m["omega"][0]
    tr = t / tc
    if fn == "lee_kesler_pressure":
        f0 = mpmath.mpf("5.92714") - mpmath.mpf("6.09648") / tr - mpmath.mpf(
            "1.28862") * mpmath.ln(tr) + mpmath.mpf("0.169347") * pw(tr, 6)
        f1 = mpmath.mpf("15.2518") - mpmath.mpf("15.6875") / tr - mpmath.mpf(
            "13.4721") * mpmath.ln(tr) + mpmath.mpf("0.43577") * pw(tr, 6)
        return pc * mpmath.exp(f0) * mpmath.exp(om * f1)
    tau = 1 - tr
    parts = [mpmath.fsum(mpmath.mpf(q) * pw(tau, e) for q, e in zip(k, (1, 1.5, 2.5, 5),
                                                                       strict=True)) / tr
             for k in fm.AW]
    return pc * mpmath.exp(parts[0] + om * (parts[1] + om * parts[2]))


def s_dippr(fn: str, m: dict[str, list[fm.Num]], t: fm.Num) -> fm.Num:
    """Second forms of the DIPPR 101, 102, 105, 106 and 107 equations."""
    k = m["c"]
    if fn == "dippr_101":
        return mpmath.exp(k[0]) * mpmath.exp(k[1] / t) * pw(t, k[2]) * mpmath.exp(
            k[3] * pw(t, k[4]))
    if fn == "dippr_102":
        return k[0] * pw(t, k[1]) * t * t / (t * t + k[2] * t + k[3])
    if fn == "dippr_105":
        return k[0] * mpmath.exp(-(1 + pw(1 - t / k[2], k[3])) * mpmath.ln(k[1]))
    if fn == "dippr_106":
        tr = t / m["tc"][0]
        return k[0] * pw(1 - tr, mpmath.polyval([k[4], k[3], k[2], k[1]], tr))
    u, v = k[2] / t, k[4] / t
    return k[0] + k[1] * (u * mpmath.csch(u)) ** 2 + k[3] * (v * mpmath.sech(v)) ** 2


def s_density(fn: str, m: dict[str, list[fm.Num]], t: fm.Num) -> fm.Num:
    """Second forms of Rackett and COSTALD."""
    tc = m["tc"][0]
    w = 1 - t / tc
    if fn == "rackett_volume":
        z = m["zra"][0]
        return mpmath.mpf(fm.R_TEXT) * tc / m["pc"][0] * mpmath.exp(
            (1 + pw(w, mpmath.mpf(2) / 7)) * mpmath.ln(z))
    if fn == "rackett_volume_ref":
        z, tref = m["zra"][0], m["t_ref"][0]
        phi = pw(w, mpmath.mpf(2) / 7) - pw(1 - tref / tc, mpmath.mpf(2) / 7)
        return m["v_ref"][0] * mpmath.exp(phi * mpmath.ln(z))
    tr = t / tc
    v0 = 1 + mpmath.fsum(mpmath.mpf(q) * pw(w, mpmath.mpf(i + 1) / 3)
                         for i, q in enumerate(fm.COSTALD_V0))
    vd = mpmath.polyval([mpmath.mpf(q) for q in reversed(fm.COSTALD_VD)], tr) / (
        tr - mpmath.mpf("1.00001"))
    return m["v_star"][0] * v0 * (1 - m["omega"][0] * vd)


def s_transport(fn: str, m: dict[str, list[fm.Num]], t: fm.Num, x: Sequence[fm.Num]) -> fm.Num:
    """Second forms of the transport estimates."""
    r = mpmath.mpf(fm.R_TEXT)
    if fn == "letsou_stiel_viscosity":
        tc, pc, om, mw = m["tc"][0], m["pc"][0], m["omega"][0], m["mw"][0]
        tr = t / tc
        num = mpmath.polyval([mpmath.mpf("0.75") + om * mpmath.mpf("3.4"),
                              -mpmath.mpf("2.135") - om * mpmath.mpf("7.674"),
                              mpmath.mpf("1.5174") + om * mpmath.mpf("4.2552")], tr)
        return num * mpmath.mpf("1e-5") * mpmath.sqrt(mw) * pw(pc, mpmath.mpf(2) / 3) / (
            mpmath.mpf("2173.424") * pw(tc, mpmath.mpf(1) / 6))
    if fn == "chapman_enskog_viscosity":
        mw, sg, ek = m["mw"][0], m["sigma"][0], m["eps_k"][0]
        ts = t / ek
        om = mpmath.mpf("1.16145") * pw(ts, mpmath.mpf("-0.14874")) + mpmath.mpf(
            "0.52487") / mpmath.exp(mpmath.mpf("0.77320") * ts) + mpmath.mpf(
            "2.16178") / mpmath.exp(mpmath.mpf("2.43787") * ts)
        return mpmath.mpf("26.69") * mpmath.sqrt(mw) * mpmath.sqrt(t) / sg**2 / om / 10**7
    if fn == "sato_riedel_conductivity":
        tc, tb, mw = m["tc"][0], m["tb"][0], m["mw"][0]
        e = mpmath.mpf(2) / 3
        return mpmath.mpf("1.11") * (3 + 20 * pw(1 - t / tc, e)) / (
            (3 + 20 * pw(1 - tb / tc, e)) * mpmath.sqrt(mw))
    mw = m["mw"][0] / 1000
    cv, eta = x[0], x[1]
    if fn == "eucken_conductivity":
        return eta * cv / mw * (1 + mpmath.mpf(9) / 4 * r / cv)
    return eta * cv / mw * (mpmath.mpf("1.32") + mpmath.mpf("1.77") * r / cv)


def s_vaporization(fn: str, m: dict[str, list[fm.Num]], t: fm.Num, x: Sequence[fm.Num]) -> fm.Num:
    """Second forms of the enthalpy of vaporization methods."""
    r = mpmath.mpf(fm.R_TEXT)
    tc = m["tc"][0]
    if fn == "watson_enthalpy":
        tref, href, n = m["t_ref"][0], m["h_ref"][0], m["n"][0]
        if t == tc:
            return mpmath.mpf(0)
        return href * mpmath.exp(n * (mpmath.ln(tc - t) - mpmath.ln(tc - tref)))
    if fn == "pitzer_enthalpy":
        w = 1 - t / tc
        return r * tc * mpmath.fsum([mpmath.mpf("7.08") * pw(w, mpmath.mpf("0.354")),
                                     mpmath.mpf("10.95") * m["omega"][0]
                                     * pw(w, mpmath.mpf("0.456"))])
    tb, lp = x[0], mpmath.ln(m["pc"][0]) - mpmath.ln(fm.BAR)
    if fn == "riedel_enthalpy":
        return mpmath.mpf("1.093") * r * tb * (lp - mpmath.mpf("1.013")) / (
            mpmath.mpf("0.930") - tb / tc)
    tbr = tb / tc
    return r * tb * (mpmath.mpf("3.978") * tbr - mpmath.mpf("3.958") + mpmath.mpf("1.555")
                     * lp) / (mpmath.mpf("1.07") - tbr)


LINEAR = {"joback_tb": ("198", "1"), "joback_tm": ("122.5", "1"),
          "joback_vc": ("17.5", "1e-6"), "joback_hf": ("68.29", "1e3"),
          "joback_gf": ("53.88", "1e3"), "joback_hvap": ("15.30", "1e3"),
          "joback_hfus": ("-0.88", "1e3"), "lydersen_vc": ("40", "1e-6"),
          "cg_vc": ("-0.00435", "1e-3")}
LOGS = {"cg_tc": "181.128", "cg_tb": "204.359", "cg_tm": "102.425"}


def s_joback_viscosity(m: dict[str, list[fm.Num]], t: fm.Num) -> fm.Num:
    """Product form of the Joback liquid viscosity."""
    s, mp = m["sums"], mpmath.mpf
    return m["mw"][0] * mpmath.exp(s[0] / t) * mpmath.exp(mp("-597.82") / t) * mpmath.exp(
        s[1] - mp("11.202"))


GROUP_S: dict[str, Callable[[Sequence[fm.Num]], fm.Num]] = {
    "joback_tc": lambda x: x[0] / (mpmath.mpf("0.584") + x[1] * (mpmath.mpf("0.965") - x[1])),
    "joback_pc": lambda x: fm.BAR * pw(mpmath.mpf("0.113") + mpmath.mpf("0.0032") * x[0]
                                       - x[1], -2),
    "lydersen_tc": lambda x: x[0] / (mpmath.mpf("0.567") + x[1] * (1 - x[1])),
    "lydersen_pc": lambda x: fm.ATM * x[0] * pw(mpmath.mpf("0.34") + x[1], -2),
    "cg_pc": lambda x: fm.BAR * mpmath.fsum([pw(x[0] + mpmath.mpf("0.10022"), -2),
                                             mpmath.mpf("1.3705")]),
    "cg_omega": lambda x: mpmath.mpf("0.4085") * mpmath.exp(
        mpmath.ln(mpmath.ln(x[0] + mpmath.mpf("1.1507"))) / mpmath.mpf("0.5050")),
}


def s_groups(fn: str, m: dict[str, list[fm.Num]], t: fm.Num, x: Sequence[fm.Num]) -> fm.Num:
    """Second forms of the group-contribution methods (fsum, power and atanh forms)."""
    if fn in LINEAR:
        add, unit = (mpmath.mpf(v) for v in LINEAR[fn])
        return mpmath.fsum([add * unit, x[0] * unit])
    if fn == "joback_viscosity":
        return s_joback_viscosity(m, t)
    if fn in GROUP_S:
        return GROUP_S[fn](x)
    return mpmath.mpf(LOGS[fn]) * 2 * mpmath.atanh((x[0] - 1) / (x[0] + 1))


Pairs = list[tuple[fm.Num, fm.Num]]
Args = tuple[str, fm.Case, dict[str, list[fm.Num]], fm.Num, list[fm.Num], list[fm.Num]]


def s_round_trip(a: Args) -> Pairs:
    """Inverse round trips: Antoine both ways, the Lee-Kesler acentric factor."""
    fn, c, _m, tt, xs, o = a
    mp = fm.Mp()
    if fn == "antoine_pressure":
        return [(tt, fm.antoine_temperature(mp, c, None, [o[0]])[0])]
    if fn == "antoine_temperature":
        return [(xs[0], fm.antoine_pressure(mp, c, o[0], [])[0])]
    cc = {**c, "omega": [o[0]]}
    return [(mpmath.mpf(fm.ATM), fm.lee_kesler_pressure(mp, cc, xs[0], [])[0])]


def s_thermo(a: Args) -> Pairs:
    """NASA and Shomate: cp by the derivative of h; h and s by the quadrature of cp."""
    fn, c, _m, tt, _xs, o = a
    if fn.endswith(("_cp_r", "_cp")):
        return [(o[0], cp_by_diff(fn, c, tt))]
    if fn.endswith(("_h_rt", "_enthalpy")):
        return [(o[0], quad_h(fn, c, tt, mpmath.mpf(700)))]
    return [(o[0], quad_s(fn, c, tt, mpmath.mpf(700)))]


def s_other(a: Args) -> Pairs:
    """Return the pairs of the remaining keys: a second algebraic form of the equation."""
    fn, _c, m, tt, xs, o = a
    if fn == "group_sum":
        return [(o[0], mpmath.fsum(p * q for p, q in zip(m["counts"], m["values"],
                                                        strict=True)))]
    if fn in ("dippr_100", "dippr_104", "joback_cp"):
        return [(o[0], s_poly(fn, m, tt))]
    if fn.startswith("dippr"):
        return [(o[0], s_dippr(fn, m, tt))]
    family = {"rackett_volume": s_density, "rackett_volume_ref": s_density,
              "costald_volume": s_density}
    if fn in family:
        return [(o[0], family[fn](fn, m, tt))]
    return [(o[0], s_by_prefix(fn)(fn, m, tt, xs))]


def s_by_prefix(fn: str) -> Callable[..., fm.Num]:
    """Return the second-form function of a key."""
    if fn.endswith(("_viscosity", "_conductivity")) and fn != "joback_viscosity":
        return s_transport
    if fn in ("watson_enthalpy", "pitzer_enthalpy", "riedel_enthalpy", "chen_enthalpy"):
        return s_vaporization
    if fn.startswith(("joback", "lydersen", "cg_")):
        return s_groups
    return s_vapor


ROUND_TRIP = {"antoine_pressure", "antoine_temperature", "lee_kesler_acentric"}
THERMO = {"nasa7_cp_r", "nasa7_h_rt", "nasa7_s_r", "nasa9_cp_r", "nasa9_h_rt", "nasa9_s_r",
          "shomate_cp", "shomate_enthalpy", "shomate_entropy"}


def route_s(fn: str, c: fm.Case, t: float | None, x: list[float], o: list[fm.Num]) -> Pairs:
    """Return (expected, route S value) pairs that must agree (see the module doc)."""
    tt = None if t is None else mpmath.mpf(t)
    a: Args = (fn, c, mp_case(c), tt, [mpmath.mpf(v) for v in x], o)
    if fn in ROUND_TRIP:
        return s_round_trip(a)
    if fn in THERMO:
        return s_thermo(a)
    return s_other(a)


# ---- the oracle, the mirror and the rows --------------------------------------------------


def evaluate(fn: str, b: fm.Backend, c: fm.Case, t: float | None, x: list[float]) -> list[fm.Num]:
    """Evaluate a key (record keys through their record)."""
    if fn in ("record_eval", "parse_record"):
        cid = int(c["record"][0])
        form = RECORD_FORM[cid]
        coef = [float(v) for v in RECORDS[cid].split(";")[7].split()]
        if fn == "parse_record":
            parts = RECORDS[cid].split(";")
            return [b.num(float(parts[5])), b.num(float(parts[6]))] + [b.num(v) for v in coef]
        return fm.FORMULAS[fm.RECORD_FORMS[form][1]](b, fm.record_case(form, coef), t, x)
    return fm.FORMULAS[fn](b, c, t, x)


def inner_key(fn: str, c: fm.Case) -> str:
    """Return the formula key of a row (the mapped key of a record row)."""
    if fn == "record_eval":
        return fm.RECORD_FORMS[RECORD_FORM[int(c["record"][0])]][1]
    return fn


def scale_of(key: str, o: float) -> float:
    """Return the scale of the bound: |o| for the relative keys, else max(|o|, 1)."""
    return abs(o) if key in RELATIVE else max(abs(o), 1.0)


def no_value(key: str, o: float, ty: str) -> bool:
    """Return True when the oracle value gives NoValue in the type."""
    if math.isnan(o) or (key in POSITIVE and o < 0):
        return True
    with np.errstate(all="ignore"):
        r = o if ty == "64" else float(np.float32(o))
    return (not math.isfinite(r)) or (o != 0 and abs(r) < TINY[ty])


def r32(v: float) -> float:
    """Round to float32 and back to float64."""
    with np.errstate(all="ignore"):
        return float(np.float64(np.float32(v)))


def one_spec(spec: Spec) -> dict[str, list[float]]:
    """Compute routes O and S and both mirrors of one value spec."""
    fn, cid, t, x, _ = spec
    c = CASES[cid]
    with mpmath.workdps(O_DPS):
        o = evaluate(fn, fm.Mp(), c, t, x)
    of = [float(v) for v in o]
    key = inner_key(fn, c)
    if all(math.isfinite(v) for v in of) and fn != "parse_record":
        with mpmath.workdps(S_DPS):
            mm = list(o)
            sfn, sc = (key, fm.record_case(RECORD_FORM[cid], [float(v) for v in RECORDS[
                cid].split(";")[7].split()])) if fn == "record_eval" else (fn, c)
            for i, (ev, sv) in enumerate(route_s(sfn, sc, t, x, mm)):
                sc_mp = abs(ev) if key in RELATIVE else max(abs(ev), 1)
                if abs(ev - sv) > S_TOL * sc_mp:
                    msg = f"routes O and S differ: {spec} [{i}] {ev} {sv}"
                    raise SystemExit(msg)
    with np.errstate(all="ignore"):
        m64 = [float(v) for v in evaluate(fn, fm.F64(), c, t, x)]
    return {"o": of, "m64": m64, "m32": [r32(v) for v in m64]}


def fmt(v: float | None) -> str:
    """Format a number so that it reads back exactly ('-' for None)."""
    if v is None:
        return "-"
    return repr(float(v))


def check_mirror(spec: Spec, res: dict[str, list[float]], ty: str, key: str) -> bool:
    """Return True for a NoValue row; stop when the oracle and the mirror disagree on it."""
    nv = any(no_value(key, v, ty) for v in res["o"])
    mv = [v for v in res["m64"] if not math.isnan(v)]
    mnv = len(mv) < len(res["o"]) or any(no_value(key, v, ty) for v in mv)
    if nv != mnv:
        msg = f"oracle and mirror disagree on NoValue ({ty}): {spec} {res}"
        raise SystemExit(msg)
    return nv


def worst_errors(results: list[dict[str, list[float]] | None]) -> dict[str, dict[str, float]]:
    """Return the largest mirror error (in eps * scale) of each key and type."""
    worst: dict[str, dict[str, float]] = {"64": {}, "32": {}}
    for spec, res in zip(SPECS, results, strict=True):
        if res is None:
            continue
        key = inner_key(spec[0], CASES[spec[1]])
        for ty in ("64", "32"):
            if check_mirror(spec, res, ty, key):
                continue
            for ov, mv in zip(res["o"], res[f"m{ty}"], strict=True):
                sc = scale_of(key, ov)
                e = abs(mv - ov) / (EPS[ty] * sc) if sc > 0 else (0.0 if mv == ov else INF)
                if not math.isfinite(e):
                    msg = f"mirror of an exact {ov} is {mv}: {spec}"
                    raise SystemExit(msg)
                worst[ty][spec[0]] = max(worst[ty].get(spec[0], 0.0), e)
    return worst


def build() -> tuple[list[list[str]], list[list[str]], dict[str, dict[str, int]]]:
    """Return the rows of both files and the k of each key and type."""
    results = [None if s[4] else one_spec(s) for s in SPECS]
    worst = worst_errors(results)
    ks = {ty: {fn: max(16, 2 ** math.ceil(math.log2(max(4 * v, 1.0)))) for fn, v in w.items()}
          for ty, w in worst.items()}
    out: dict[str, list[list[str]]] = {"64": [], "32": []}
    for spec, res in zip(SPECS, results, strict=True):
        fn, cid, t, x, code = spec
        key = inner_key(fn, CASES[cid])
        head = [fn, str(cid), fmt(t), ",".join(fmt(v) for v in x) or "-"]
        for ty in ("64", "32"):
            if res is None or check_mirror(spec, res, ty, key):
                out[ty].append([*head, "-", code or "NoValue", "-", "-", "-"])
                continue
            for i, ov in enumerate(res["o"]):
                out[ty].append([*head, str(i), "-", fmt(ov), fmt(scale_of(key, ov)),
                                str(ks[ty][fn])])
    return out["64"], out["32"], ks


COLUMNS = ["function", "case", "t", "x", "i", "error", "o", "scale", "k"]


def header(date: str, ty: str, ks: dict[str, int]) -> list[str]:
    """Return the header lines of a values file."""
    eps = "2^-52" if ty == "float64" else "2^-23"
    kk = ", ".join(f"{fn} {k}" for fn, k in ks.items())
    versions = f"mpmath {mpmath.__version__}; numpy {np.__version__}"
    return [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; python "
         f"{platform.python_version()}; {versions}"),
        (f"# type: {ty}; case = a case of tests/fixtures/cases.tsv; t in K ('-': none); "
         "x = the extra arguments of the row in the order of the module doc ('-': none)"),
        ("# i: the output index (parse_record: 0 = tmin, 1 = tmax, 2 + j = coefficient j; "
         "every other key: 0)"),
        (f"# route O: o = mpmath at {O_DPS} digits of tools/oracle/formulas.py, rounded to f64; "
         f"route S at {S_DPS} digits agrees within {S_TOL} * scale"),
        (f"# bound: |y - o| <= k * eps * scale, eps = {eps}; scale = |o| for the keys with a "
         "positive result and dippr_102, dippr_105, dippr_106, parse_record (a row with scale 0 "
         "must give exactly o); max(|o|, 1) for the other keys; record_eval: the rule of its form"),
        ("# k: the smallest power of two at least 4 times the largest error of the float mirror "
         "(numpy float64 in the operation order of the module docs; f32: its rounded value)"),
        ("# error: InvalidInput:<argument>; NoValue (the oracle value is not finite, is below "
         "the smallest normal magnitude of the type and not 0, or is less than 0 for a positive "
         "result); i is '-' on an error row"),
        f"# k by key: {kk}",
    ]


def case_lines(date: str) -> list[str]:
    """Return the lines of cases.tsv."""
    out = [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; the cases of the rows",
        ("# test inputs, not property data; values are float32-exact; vectors comma-separated; "
         "record: the record id of tests/fixtures/records.tsv; none: a case without fields"),
        "case\tfield\tvalues",
    ]
    for cid in sorted(CASES):
        if not CASES[cid]:
            out.append(f"{cid}\tnone\t-")
        for field, vals in CASES[cid].items():
            text = [str(int(v)) if field == "record" else fmt(v) for v in vals]
            out.append(f"{cid}\t{field}\t{','.join(text) or '-'}")
    return out


def record_lines(date: str) -> list[str]:
    """Return the lines of records.tsv."""
    out = [
        f"# generator: tools/oracle/gen_fixtures.py {VERSION}; date {date}; loader records",
        "# invented test records, not property data; the line is the text after the tab",
        "record\tline",
    ]
    out += [f"{cid}\t{RECORDS[cid]}" for cid in sorted(RECORDS)]
    return out


def main() -> int:
    """Write the fixture files and the MANIFEST."""
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--date", required=True)
    args = ap.parse_args()
    for make in (vapor_cases, group_cases, vapor_cs_cases, dippr_cases, nasa_cases,
                 density_cases, transport_cases, vaporization_cases, joback_cases,
                 group_method_cases, loader_cases):
        make()
    r64, r32_rows, ks = build()
    files = {
        "cases.tsv": case_lines(args.date),
        "records.tsv": record_lines(args.date),
        "values.tsv": [*header(args.date, "float64", ks["64"]), "\t".join(COLUMNS),
                       *("\t".join(r) for r in r64)],
        "values_f32.tsv": [*header(args.date, "float32", ks["32"]), "\t".join(COLUMNS),
                           *("\t".join(r) for r in r32_rows)],
    }
    FIX.mkdir(parents=True, exist_ok=True)
    manifest = ["# sha256 data-rows path (written by tools/oracle/gen_fixtures.py)"]
    for name, lines in files.items():
        path = FIX / name
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        body = [ln for ln in lines if not ln.startswith("#")]
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest.append(f"{digest} {len(body) - 1} tests/fixtures/{name}")
    for src in ("formulas.py", "gen_fixtures.py"):
        path = ROOT / "tools" / "oracle" / src
        manifest.append(f"{hashlib.sha256(path.read_bytes()).hexdigest()} 0 tools/oracle/{src}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")
    print(f"rows f64 {len(r64)}, f32 {len(r32_rows)}, specs {len(SPECS)}, cases {len(CASES)}")
    print("k f64:", ks["64"])
    print("k f32:", ks["32"])
    return 0


if __name__ == "__main__":
    sys.exit(main())
