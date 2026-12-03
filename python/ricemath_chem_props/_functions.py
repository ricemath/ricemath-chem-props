# Copyright (c) 2026 Kevin J. Rice
"""The public functions, made from one table through one factory."""

from __future__ import annotations

import ctypes
import inspect
from typing import TYPE_CHECKING

from ._errors import check
from ._native import LIB, PROTOTYPES, Detail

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


def _convert(kind: str, value: object, real: type[ctypes.c_double], name: str) -> list[object]:
    """Turn one Python argument into the C arguments of its kind."""
    if kind == "real":
        return [float(value)]  # type: ignore[arg-type]
    if kind == "text":
        data = str(value).encode("utf-8")
        return [data, len(data)]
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
    out_type = ctypes.c_int32 if out_kind == "int" else real
    argtypes: list[object] = []
    annotations: dict[str, object] = {}
    for kind, param in zip(kinds, params, strict=True):
        if kind == "real":
            argtypes.append(real)
            annotations[param] = float
        elif kind == "text":
            argtypes += [ctypes.c_char_p, ctypes.c_size_t]
            annotations[param] = str
        else:
            argtypes.append(ctypes.POINTER(real))
            if kind == "slice":
                argtypes.append(ctypes.c_size_t)
            annotations[param] = "Sequence[float]"
    public = name + ("_f32" if f32 else "")
    cfunc = getattr(LIB, f"rm_chemprops_{public}")
    cfunc.argtypes = [*argtypes, ctypes.POINTER(out_type), ctypes.POINTER(Detail)]
    cfunc.restype = ctypes.c_int32
    returns = bool if out_kind == "int" else float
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
        return returns(out.value)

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
    name + suffix: _make(name, params, f32=bool(suffix))
    for name, params in PARAMETERS.items()
    for suffix in ("", "_f32")
}

__all__ = list(FUNCTIONS)
