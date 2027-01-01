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

from ._errors import ChemPropsError, check
from ._native import LIB, Detail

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
    if isinstance(value, Fraction) and value.denominator == 1:
        value = value.numerator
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
    function = getattr(LIB, f"rm_chemprops_{name}_ratio")
    output_type = _Ratio if exact else ctypes.c_double
    function.argtypes = [_Ratio] * len(args) + [ctypes.POINTER(output_type), ctypes.POINTER(Detail)]
    function.restype = ctypes.c_int32
    output = output_type()
    detail = Detail()
    ratios = [_ratio(value) for value in args]
    try:
        check(function(*ratios, ctypes.byref(output), ctypes.byref(detail)), detail)
    except ChemPropsError as error:
        error_type = getattr(sys.modules[__package__], type(error).__name__)
        if error_type is type(error):
            raise
        fields = {
            field: getattr(error, field)
            for field in ("expected", "found", "index", "expected_value", "found_value")
        }
        public_error = error_type(error.status, error.name, error.reason, **fields)
        raise public_error from error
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
        _checked(value)
        if kind == "real"
        else [_checked(item) for item in value]
        if kind == "array"
        else value
        for value, kind in zip(args, kinds, strict=True)
    ]


def _wrap(
    name: str,
    form: tuple[tuple[str, ...], tuple[str, ...], str, bool, bool, bool],
    functions: Mapping[str, Callable[..., object]],
    *,
    force_f32: bool = False,
) -> Callable[..., object]:
    """Keep the original signature and plain backend, selecting a form only when needed."""
    params, kinds, mode, c_ratio, f32, integer = form
    plain = functions[name + "_f32"] if force_f32 else functions[name]
    single = functions[name + "_f32"] if f32 else None
    signature = inspect.Signature(
        [inspect.Parameter(param, inspect.Parameter.POSITIONAL_OR_KEYWORD) for param in params]
    )

    @functools.wraps(plain)
    def dispatch(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        arguments = tuple(bound.arguments.values())
        values = _values(arguments, kinds)
        if any(isinstance(value, bool) for value in values):
            msg = "bool is not a real input"
            raise TypeError(msg)
        if force_f32:
            return plain(*_converted(arguments, kinds))
        if values and all(_is_float32(value) for value in values):
            if single is None:
                msg = f"{name} has no f32 form"
                raise TypeError(msg)
            return single(*arguments)
        has_exact = any(isinstance(value, (int, Fraction)) for value in values)
        if not has_exact:
            return plain(*args, **kwargs)
        if mode == "-" or (not integer and any(isinstance(value, int) for value in values)):
            msg = f"{name} has no form for these exact inputs"
            raise TypeError(msg)
        # A float beside exact inputs selects the plain path after checking integers.
        if all(isinstance(value, (int, Fraction)) for value in values) and c_ratio:
            if mode != "exact":
                for value in values:
                    _checked(value)
            return _exact_call(name, list(arguments), exact=mode == "exact")
        return plain(*_converted(arguments, kinds))

    dispatch.__signature__ = signature
    return dispatch
