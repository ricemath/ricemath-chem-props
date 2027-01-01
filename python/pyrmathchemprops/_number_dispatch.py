# Copyright (c) 2026 Kevin J. Rice
"""Dispatch existing names by their numeric inputs without importing NumPy."""

from __future__ import annotations

import ctypes
import functools
import inspect
import math
import sys
from fractions import Fraction
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable, Mapping


class _Ratio(ctypes.Structure):
    """Mirror of the caller-owned C ratio."""

    _fields_ = (("num", ctypes.c_int64), ("den", ctypes.c_int64))


def _is_float32(value: object) -> bool:
    """Check only a NumPy module that the caller already imported."""
    numpy = sys.modules.get("numpy")
    scalar = getattr(numpy, "float32", None)
    return scalar is not None and isinstance(value, scalar)


def _checked(value: object) -> object:
    """Convert exact inputs, refusing integers that binary64 cannot represent."""
    if isinstance(value, bool):
        msg = "bool is not a real input"
        raise TypeError(msg)
    if isinstance(value, int):
        rounded = float(value)
        if not math.isfinite(rounded) or int(rounded) != value:
            msg = "integer is not exactly representable as float"
            raise ValueError(msg)
        return rounded
    return float(value) if isinstance(value, Fraction) else value


def _ratio(value: int | Fraction) -> _Ratio:
    fraction = Fraction(value)
    if not (-(2**63) <= fraction.numerator < 2**63 and 0 < fraction.denominator < 2**63):
        msg = "ratio numerator and denominator must fit signed 64 bits"
        raise OverflowError(msg)
    return _Ratio(fraction.numerator, fraction.denominator)


def _exact_call(name: str, args: list[object], *, exact: bool) -> object:
    """Call the C ratio entry, including its domain and overflow checks."""
    from ._errors import check
    from ._native import LIB, Detail

    function = getattr(LIB, f"rm_chemprops_{name}_ratio")
    output_type = _Ratio if exact else ctypes.c_double
    function.argtypes = [_Ratio] * len(args) + [ctypes.POINTER(output_type), ctypes.POINTER(Detail)]
    function.restype = ctypes.c_int32
    output = output_type()
    detail = Detail()
    ratios = [_ratio(value) for value in args]
    check(function(*ratios, ctypes.byref(output), ctypes.byref(detail)), detail)
    return Fraction(output.num, output.den) if exact else output.value


def _values(args: tuple[object, ...], kinds: tuple[str, ...]) -> list[object]:
    """Read the real arguments, including sequence elements but excluding records and text."""
    result = []
    for value, kind in zip(args, kinds, strict=True):
        if kind == "real":
            result.append(value)
        elif kind == "array":
            result.extend(value)
    return result


def _converted(args: tuple[object, ...], kinds: tuple[str, ...]) -> list[object]:
    """Keep nonnumeric arguments intact and check every numeric element."""
    return [
        _checked(value) if kind == "real" else
        [_checked(item) for item in value] if kind == "array" else value
        for value, kind in zip(args, kinds, strict=True)
    ]


def _wrap(
    name: str,
    params: tuple[str, ...],
    kinds: tuple[str, ...],
    mode: str,
    c_ratio: bool,
    functions: Mapping[str, Callable[..., object]],
) -> Callable[..., object]:
    """Keep the original signature and plain backend, selecting a form only when needed."""
    plain = functions[name]
    single = functions[name + "_f32"]
    signature = inspect.Signature([
        inspect.Parameter(param, inspect.Parameter.POSITIONAL_OR_KEYWORD) for param in params
    ])

    @functools.wraps(plain)
    def dispatch(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        arguments = tuple(bound.arguments.values())
        values = _values(arguments, kinds)
        if any(isinstance(value, bool) for value in values):
            msg = "bool is not a real input"
            raise TypeError(msg)
        if values and all(_is_float32(value) for value in values):
            return single(*arguments)
        has_exact = any(isinstance(value, (int, Fraction)) for value in values)
        if not has_exact:
            return plain(*args, **kwargs)
        # A float beside exact inputs selects the plain path after checking integers.
        if all(isinstance(value, (int, Fraction)) for value in values) and c_ratio:
            if mode != "exact":
                for value in values:
                    _checked(value)
            return _exact_call(name, list(arguments), exact=mode == "exact")
        return plain(*_converted(arguments, kinds))

    dispatch.__signature__ = signature
    return dispatch
