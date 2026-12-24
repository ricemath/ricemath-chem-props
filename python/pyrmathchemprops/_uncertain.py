# Copyright (c) 2026 Kevin J. Rice
"""Measured arguments: the plain path rejects them first, then `_propagate` of the C library."""

from __future__ import annotations

import ctypes
import math
import warnings
from typing import TYPE_CHECKING

from ._errors import NoValueError, check
from ._native import LIB, Detail

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

NOTE_NEAR_LIMIT = 1
NOTE_UNAVAILABLE = 2
_POSITION_SHIFT = 8


class NearLimitWarning(UserWarning):
    """An input interval of two standard deviations leaves the range of its function."""


class MeasuredOut(ctypes.Structure):
    """Mirror of `rm_measured_out`; the field type follows the precision."""

    _fields_ = (("value", ctypes.c_double), ("std_dev", ctypes.c_double), ("note", ctypes.c_int32))


class MeasuredOutF32(ctypes.Structure):
    """Mirror of `rm_measured_out_f32`."""

    _fields_ = (("value", ctypes.c_float), ("std_dev", ctypes.c_float), ("note", ctypes.c_int32))


def is_measured(value: object) -> bool:
    """Say whether `value` has `nominal` and `std_dev`; call only after the plain path fails."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def _std_dev(value: object, name: str) -> float:
    sigma = float(value.std_dev)  # type: ignore[attr-defined]
    if not math.isfinite(sigma) or sigma < 0.0:
        msg = f"std_dev of {name} must be finite and not negative, got {sigma}"
        raise ValueError(msg)
    return sigma


def _correlation(args: Sequence[object], sigmas: Sequence[float]) -> list[float] | None:
    """Build the row-major correlation from `covariance` of the inputs; None when absent."""
    count = len(args)
    found = False
    matrix = [1.0 if i == j else 0.0 for i in range(count) for j in range(count)]
    for i in range(count):
        for j in range(i + 1, count):
            cov = getattr(args[i], "covariance", None)
            other = args[j] if cov is not None else args[i]
            cov = cov if cov is not None else getattr(args[j], "covariance", None)
            if cov is None or sigmas[i] == 0.0 or sigmas[j] == 0.0:
                continue
            found = True
            rho = float(cov(other)) / (sigmas[i] * sigmas[j])
            matrix[i * count + j] = rho
            matrix[j * count + i] = rho
    return matrix if found else None


def _declare(cfunc: Callable[..., int], real: type, out_type: type) -> None:
    """Set the ctypes signature of a `_propagate` entry."""
    pointer = ctypes.POINTER
    cfunc.argtypes = [
        pointer(real),
        pointer(real),
        pointer(real),
        pointer(out_type),
        pointer(real),
        pointer(Detail),
    ]  # type: ignore[attr-defined]
    cfunc.restype = ctypes.c_int32  # type: ignore[attr-defined]


def _split(params: tuple[str, ...], args: Sequence[object]) -> tuple[list[float], list[float]]:
    """Return the nominals and the standard deviations; exact inputs get zero."""
    nominals: list[float] = []
    sigmas: list[float] = []
    for param, arg in zip(params, args, strict=True):
        measured = is_measured(arg)
        sigmas.append(_std_dev(arg, param) if measured else 0.0)
        nominals.append(float(arg.nominal if measured else arg))  # type: ignore[attr-defined]
    return nominals, sigmas


def _report(out: MeasuredOut | MeasuredOutF32, name: str, params: tuple[str, ...]) -> None:
    """Raise for an unavailable output; warn for an input near its limit."""
    kind = out.note & 255
    if kind == NOTE_UNAVAILABLE:
        unavailable = Detail(
            field=name.encode()[:31],
            reason=LIB.rm_chemprops_note_text(out.note)[:127],
        )
        raise NoValueError(2 + 256 * (len(params) + 1), unavailable)
    if kind == NOTE_NEAR_LIMIT:
        position = (out.note >> _POSITION_SHIFT) - 1
        who = params[position] if 0 <= position < len(params) else "an input"
        warnings.warn(
            f"{name}: input {who} is within two standard deviations of its limit",
            NearLimitWarning,
            stacklevel=5,
        )


def propagate(
    name: str,
    params: tuple[str, ...],
    args: Sequence[object],
    *,
    f32: bool,
) -> object:
    """Evaluate `name` for measured `args`: value + sum(g[i] * (x[i] - x[i].nominal))."""
    count = len(args)
    real = ctypes.c_float if f32 else ctypes.c_double
    out_type = MeasuredOutF32 if f32 else MeasuredOut
    cfunc = getattr(LIB, f"rm_chemprops_{name}_propagate{'_f32' if f32 else ''}")
    _declare(cfunc, real, out_type)
    nominals, sigmas = _split(params, args)
    corr = _correlation(args, sigmas)
    r = (real * (count * count))(*corr) if corr is not None else None
    out = out_type()
    gradient = (real * count)()
    detail = Detail()
    check(
        cfunc(
            (real * count)(*nominals),
            (real * count)(*sigmas),
            r,
            ctypes.byref(out),
            gradient,
            ctypes.byref(detail),
        ),
        detail,
    )
    _report(out, name, params)
    terms = [gradient[i] * (arg - arg.nominal) for i, arg in enumerate(args) if sigmas[i] != 0.0]  # type: ignore[attr-defined]
    return out.value + sum(terms) if terms else out.value


LIB.rm_chemprops_note_text.argtypes = (ctypes.c_int32,)
LIB.rm_chemprops_note_text.restype = ctypes.c_char_p


def wrap(
    name: str,
    params: tuple[str, ...],
    *,
    f32: bool,
    plain: Callable[..., object],
) -> Callable[..., object]:
    """Return `plain` unless `name` has a `_propagate` entry; else retry measured arguments."""
    suffix = "_f32" if f32 else ""
    if not hasattr(LIB, f"rm_chemprops_{name}_propagate{suffix}"):
        return plain

    def retry(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except TypeError:
            bound = plain.__signature__.bind(*args, **kwargs)  # type: ignore[attr-defined]
            values = list(bound.arguments.values())
            if not any(is_measured(v) for v in values):
                raise
            return propagate(name, params, values, f32=f32)

    for attr in ("__name__", "__qualname__", "__doc__", "__signature__"):
        setattr(retry, attr, getattr(plain, attr))
    return retry
