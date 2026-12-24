# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table through one factory."""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING

from ._errors import check
from ._native import LIB, PROTOTYPES, Detail
from ._uncertain import wrap

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

# Public name -> parameter names, in C order.
PARAMETERS: dict[str, tuple[str, ...]] = {
    "is_inchikey": ("key",),
    "cg_tc": ("sum",),
    "cg_pc": ("sum",),
    "cg_vc": ("sum",),
    "cg_tb": ("sum",),
    "cg_tm": ("sum",),
    "cg_omega": ("sum",),
    "rackett_volume": ("tc", "pc", "zra", "t"),
    "rackett_volume_ref": ("tc", "zra", "t_ref", "v_ref", "t"),
    "costald_volume": ("tc", "v_star", "omega", "t"),
    "dippr_100": ("c", "t"),
    "dippr_101": ("c", "t"),
    "dippr_102": ("c", "t"),
    "dippr_104": ("c", "t"),
    "dippr_105": ("c", "t"),
    "dippr_106": ("c", "tc", "t"),
    "dippr_107": ("c", "t"),
    "group_sum": ("counts", "values"),
    "joback_tb": ("sum",),
    "joback_tm": ("sum",),
    "joback_tc": ("tb", "sum"),
    "joback_pc": ("atoms", "sum"),
    "joback_vc": ("sum",),
    "joback_hf": ("sum",),
    "joback_gf": ("sum",),
    "joback_hvap": ("sum",),
    "joback_hfus": ("sum",),
    "joback_cp": ("sums", "t"),
    "joback_viscosity": ("mw", "sums", "t"),
}


class Record(ctypes.Structure):
    """Numeric C record; `present` is zero for blank or comment lines.

    Bounds and coefficients remain f64 even for the f32 entry points.
    """

    _fields_ = (
        ("present", ctypes.c_int32),
        ("form", ctypes.c_int32),
        ("count", ctypes.c_uint64),
        ("tmin", ctypes.c_double),
        ("tmax", ctypes.c_double),
        ("coefficients", ctypes.c_double * 8),
    )


# Parameter names and kinds follow the C exports; outputs retain the core precision.
_PART2 = {
    "lydersen_tc": (("tb", "sum"), ("real",) * 2),
    "lydersen_pc": (("mw", "sum"), ("real",) * 2),
    "lydersen_vc": (("sum",), ("real",) * 1),
    "nasa7_cp_r": (("a", "t"), ("a7", "real")),
    "nasa7_h_rt": (("a", "t"), ("a7", "real")),
    "nasa7_s_r": (("a", "t"), ("a7", "real")),
    "nasa9_cp_r": (("a", "t"), ("a9", "real")),
    "nasa9_h_rt": (("a", "t"), ("a9", "real")),
    "nasa9_s_r": (("a", "t"), ("a9", "real")),
    "shomate_cp": (("c", "t"), ("a8", "real")),
    "shomate_enthalpy": (("c", "t"), ("a8", "real")),
    "shomate_entropy": (("c", "t"), ("a8", "real")),
    "letsou_stiel_viscosity": (("tc", "pc", "omega", "mw", "t"), ("real",) * 5),
    "chapman_enskog_viscosity": (("mw", "sigma", "eps_k", "t"), ("real",) * 4),
    "sato_riedel_conductivity": (("tc", "tb", "mw", "t"), ("real",) * 4),
    "eucken_conductivity": (("mw", "cv", "eta"), ("real",) * 3),
    "eucken_modified_conductivity": (("mw", "cv", "eta"), ("real",) * 3),
    "antoine_pressure": (("a", "b", "c", "t"), ("real",) * 4),
    "antoine_temperature": (("a", "b", "c", "p"), ("real",) * 4),
    "wagner_pressure": (("coef", "tc", "pc", "t"), ("a4", "real", "real", "real")),
    "wagner36_pressure": (("coef", "tc", "pc", "t"), ("a4", "real", "real", "real")),
    "lee_kesler_pressure": (("tc", "pc", "omega", "t"), ("real",) * 4),
    "ambrose_walton_pressure": (("tc", "pc", "omega", "t"), ("real",) * 4),
    "acentric_factor": (("pc", "psat"), ("real",) * 2),
    "lee_kesler_acentric": (("tc", "pc", "tb"), ("real",) * 3),
    "watson_enthalpy": (("tc", "t_ref", "h_ref", "n", "t"), ("real",) * 5),
    "pitzer_enthalpy": (("tc", "omega", "t"), ("real",) * 3),
    "riedel_enthalpy": (("tc", "pc", "tb"), ("real",) * 3),
    "chen_enthalpy": (("tc", "pc", "tb"), ("real",) * 3),
    "parse_record": (("line",), ("text",)),
    "record_eval": (("record", "t"), ("record", "real")),
}
_PART2.update(
    {
        "wagner_temperature": (
            ("coef", "tc", "pc", "p", "t_lo", "t_hi"),
            ("a4", "real", "real", "real", "real", "real"),
        ),
        "wagner36_temperature": (
            ("coef", "tc", "pc", "p", "t_lo", "t_hi"),
            ("a4", "real", "real", "real", "real", "real"),
        ),
        "dippr_100_temperature": (("c", "y", "t_lo", "t_hi"), ("a5", "real", "real", "real")),
        "dippr_101_temperature": (("c", "y", "t_lo", "t_hi"), ("a5", "real", "real", "real")),
        "dippr_102_temperature": (("c", "y", "t_lo", "t_hi"), ("a4", "real", "real", "real")),
        "dippr_104_temperature": (("c", "y", "t_lo", "t_hi"), ("a5", "real", "real", "real")),
        "dippr_105_temperature": (("c", "y", "t_lo", "t_hi"), ("a4", "real", "real", "real")),
        "dippr_106_temperature": (
            ("c", "tc", "y", "t_lo", "t_hi"),
            ("a5", "real", "real", "real", "real"),
        ),
        "dippr_107_temperature": (("c", "y", "t_lo", "t_hi"), ("a5", "real", "real", "real")),
        "kay_tc": (("x", "tc"), ("slice", "slice")),
        "kay_pc": (("x", "pc"), ("slice", "slice")),
        "kay_omega": (("x", "omega"), ("slice", "slice")),
        "lorentz_sigma": (("sigma_i", "sigma_j"), ("real", "real")),
        "berthelot_epsilon": (("eps_i", "eps_j", "k_ij"), ("real", "real", "real")),
    },
)
PARAMETERS.update({name: params for name, (params, _) in _PART2.items()})
PROTOTYPES.update(
    {
        name: (kinds, "record" if name == "parse_record" else "real")
        for name, (_, kinds) in _PART2.items()
    },
)


def _convert(kind: str, value: object, real: type[ctypes.c_double], name: str) -> list[object]:
    """Turn one Python argument into the C arguments of its kind."""
    if kind == "real":
        return [float(value)]  # type: ignore[arg-type]
    if kind == "text":
        data = str(value).encode("utf-8")
        return [data, len(data)]
    if kind == "record":
        if not isinstance(value, Record):
            msg = f"{name} needs a Record"
            raise TypeError(msg)
        return [ctypes.byref(value)]
    values: Sequence[float] = value  # type: ignore[assignment]
    if kind == "slice":
        return [(real * len(values))(*values), len(values)]
    size = int(kind[1:])
    if len(values) != size:
        msg = f"{name} needs exactly {size} elements, got {len(values)}"
        raise ValueError(msg)
    return [(real * size)(*values)]


def _make(name: str, params: tuple[str, ...], *, f32: bool) -> Callable[..., object]:
    """Build one public function over the C entry of `name`."""
    kinds, out_kind = PROTOTYPES[name]
    real: type[ctypes.c_double] = ctypes.c_float if f32 else ctypes.c_double  # type: ignore[assignment]
    out_type = Record if out_kind == "record" else ctypes.c_int32 if out_kind == "int" else real
    argtypes: list[object] = []
    annotations: dict[str, object] = {}
    for kind, param in zip(kinds, params, strict=True):
        if kind == "real":
            argtypes.append(real)
            annotations[param] = float
        elif kind == "text":
            argtypes += [ctypes.c_char_p, ctypes.c_size_t]
            annotations[param] = str
        elif kind == "record":
            argtypes.append(ctypes.POINTER(Record))
            annotations[param] = Record
        else:
            argtypes.append(ctypes.POINTER(real))
            if kind == "slice":
                argtypes.append(ctypes.c_size_t)
            annotations[param] = "Sequence[float]"
    public = name + ("_f32" if f32 else "")
    cfunc = getattr(LIB, f"rm_chemprops_{public}")
    cfunc.argtypes = [*argtypes, ctypes.POINTER(out_type), ctypes.POINTER(Detail)]
    cfunc.restype = ctypes.c_int32
    returns = Record if out_kind == "record" else bool if out_kind == "int" else float
    signature = inspect.Signature(
        [
            inspect.Parameter(p, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=annotations[p])
            for p in params
        ],
        return_annotation=returns,
    )

    def function(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        cargs: list[object] = []
        for kind, (param, value) in zip(kinds, bound.arguments.items(), strict=True):
            cargs += _convert(kind, value, real, param)
        out = out_type()
        detail = Detail()
        check(cfunc(*cargs, ctypes.byref(out), ctypes.byref(detail)), detail)
        return out if out_kind == "record" else returns(out.value)

    doc = f"Call `rm_chemprops_{public}`; raise a `ChemPropsError` on a nonzero status."
    for attr, value in (
        ("__name__", public),
        ("__qualname__", public),
        ("__doc__", doc),
        ("__signature__", signature),
    ):
        setattr(function, attr, value)
    return function


FUNCTIONS: dict[str, Callable[..., object]] = {
    name
    + suffix: wrap(name, params, f32=bool(suffix), plain=_make(name, params, f32=bool(suffix)))
    for name, params in PARAMETERS.items()
    for suffix in ("", "_f32")
}
