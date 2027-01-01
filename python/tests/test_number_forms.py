# Copyright (c) 2026 Kevin J. Rice
"""Number forms replay the published examples and reject lossy or invalid inputs."""

from __future__ import annotations

import ast
import csv
import inspect
import operator
import struct
import sys
from dataclasses import dataclass
from fractions import Fraction
from pathlib import Path
from typing import TYPE_CHECKING
from unittest.mock import patch

import numpy as np
import pyrmathchemprops as pkg
import pytest
from pyrmathchemprops._number_forms import _FORMS

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[2]
ROWS = list(
    csv.DictReader((ROOT / "docs/number-forms.tsv").read_text().splitlines(), delimiter="\t"),
)
CASES = [row for row in ROWS if row["function"] in _FORMS]


def _ok(condition: object) -> None:
    """Fail when an observable result does not meet its expected condition."""
    if not condition:
        raise AssertionError


def _example(row: dict[str, str]) -> tuple[object, ...]:
    if row["function"] == "record_eval":
        return (pkg.parse_record("demo;;;cp;dippr100;200;500;2 0 0 0 0"), 300.0)
    return ast.literal_eval("(" + row["example"].replace("_f64", "").replace("&", "") + ",)")


def _map(args: tuple[object, ...], function: Callable[[float], object]) -> tuple[object, ...]:
    return tuple(
        [function(item) for item in value]
        if isinstance(value, list)
        else function(value)
        if isinstance(value, (int, float))
        else value
        for value in args
    )


def _bits(value: float) -> bytes:
    return struct.pack("d", value)


@pytest.mark.parametrize("row", CASES, ids=operator.itemgetter("function"))
@pytest.mark.parametrize("form", ["plain", "f32", "ratio", "integer"])
def test_each_example(row: dict[str, str], form: str) -> None:
    """Given each metadata example, when a form runs, then it agrees with its native form."""
    name = row["function"]
    function = getattr(pkg, name)
    args = _example(row)
    if form == "plain":
        _ok(_bits(function(*args)) == _bits(inspect.unwrap(function)(*args)))
    elif form == "f32":
        _ok(_bits(function(*_map(args, np.float32))) == _bits(getattr(pkg, name + "_f32")(*args)))
    else:
        exact_args = _map(args, lambda value: Fraction(str(value)))
        if form == "integer":
            exact_args = _map(
                args,
                lambda value: int(value) if value.is_integer() else Fraction(str(value)),
            )
        result = function(*exact_args)
        if row["ratio"] == "exact":
            if not isinstance(result, Fraction):
                raise AssertionError
            left, right = exact_args
            if not isinstance(left, (int, Fraction)):
                raise AssertionError
            if not isinstance(right, (int, Fraction)):
                raise AssertionError
            _ok(result == (left + right) / 2)
        else:
            if not isinstance(result, float):
                raise AssertionError
            _ok(_bits(result) == _bits(function(*args)))


def test_metadata_coverage() -> None:
    """Given every numeric row, when checked, then a dispatch or a page reason exists."""
    page = (ROOT / "python/README.md").read_text()
    for row in ROWS:
        name = row["function"]
        if row["f64"] == "-":
            continue
        if name not in _FORMS:
            _ok(name in page)
            _ok("output-buffer API" in page)
            continue
        _ok(callable(getattr(pkg, name)))
        _ok(callable(getattr(pkg, name + "_f32")))
        _ok(_FORMS[name][2] == row["ratio"])
        _ok(_FORMS[name][4] == (row["f32"] != "-"))
        _ok(_FORMS[name][5] == (row["integer"] != "-"))
    _ok(not any(name.endswith(("_ratio", "_i64")) for name in pkg.__all__))


@pytest.mark.parametrize("name", [row["function"] for row in CASES if row["ratio"] != "exact"])
def test_large_rounded_integer(name: str) -> None:
    """Given 2^53+1 in each rounded form, when called, then conversion fails before rounding."""
    row = next(row for row in CASES if row["function"] == name)
    args = list(_example(row))
    if isinstance(args[0], list):
        args[0] = [2**53 + 1, *args[0][1:]]
    elif name == "record_eval":
        args[1] = 2**53 + 1
    else:
        args[0] = 2**53 + 1
    with pytest.raises((ValueError, OverflowError)):
        getattr(pkg, name)(*args)


def test_exact_result_and_large_integer() -> None:
    """Given exact inputs, when combined, then integers beyond binary64 remain exact."""
    _ok(pkg.lorentz_sigma(3, 4) == Fraction(7, 2))
    _ok(isinstance(pkg.lorentz_sigma(3, 4), Fraction))
    _ok(pkg.lorentz_sigma(2**53 + 1, 1) == Fraction(2**53 + 2, 2))
    _ok(pkg.lorentz_sigma(sigma_j=Fraction(5, 2), sigma_i=Fraction(3, 2)) == Fraction(2))


def test_mixed_float_and_exact_inputs() -> None:
    """Given a float beside exact inputs, when called, then checked plain dispatch is used."""
    result = pkg.lorentz_sigma(Fraction(3, 2), 2.5)
    _ok(type(result) is float)
    _ok(result == Fraction(2))
    with pytest.raises(ValueError, match="exactly representable"):
        pkg.lorentz_sigma(2**53 + 1, 1.0)
    _ok(pkg.lorentz_sigma(2**54, 2.0) == pkg.lorentz_sigma(float(2**54), 2.0))


@pytest.mark.parametrize("args", [(True, 4.0), (3.0, False)])
def test_bool_refused(args: tuple[bool | float, ...]) -> None:
    """Given a bool real input, when called, then it is refused as a type error."""
    with pytest.raises(TypeError, match="bool"):
        pkg.lorentz_sigma(*args)
    with pytest.raises(TypeError, match="bool"):
        pkg.lorentz_sigma_f32(*args)
    with pytest.raises(TypeError, match="bool"):
        pkg.dippr_100([True, 0.0, 0.0, 0.0, 0.0], 300.0)


def test_zero_denominator_and_c_ratio_range() -> None:
    """Given invalid exact inputs, when made or passed, then denominator and ABI checks fail."""
    with pytest.raises(ZeroDivisionError):
        pkg.lorentz_sigma(Fraction(1, 0), Fraction(1))
    with pytest.raises(OverflowError, match="64 bits"):
        pkg.lorentz_sigma(Fraction(1, 2**64), Fraction(1))
    with pytest.raises(pkg.ChemPropsError):
        pkg.lorentz_sigma(-1, 2)


def test_f32_range_and_dispatch() -> None:
    """Given float32 inputs, when called, then the single backend runs and overflow fails."""
    _ok(_bits(pkg.joback_tb(np.float32(12.5))) == _bits(pkg.joback_tb_f32(12.5)))
    with pytest.raises((pkg.ChemPropsError, ValueError, OverflowError)):
        pkg.joback_tb_f32(1e40)
    with np.errstate(over="ignore"):
        overflow = np.float32(1e40)
    with pytest.raises((pkg.ChemPropsError, ValueError, OverflowError)):
        pkg.joback_tb(overflow)


def test_no_numpy_import() -> None:
    """Given no loaded NumPy module, when plain and integer calls run, then no import occurs."""
    with patch.dict(sys.modules):
        sys.modules.pop("numpy", None)
        _ok(pkg.lorentz_sigma(3.0, 4.0) == Fraction(7, 2))
        _ok(pkg.lorentz_sigma(3, 4) == Fraction(7, 2))
        _ok("numpy" not in sys.modules)


@pytest.mark.parametrize("name", _FORMS)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_dispatch_preserves_signature(name: str, suffix: str) -> None:
    """Given a wrapped function, when inspected, then its public signature stays intact."""
    function = getattr(pkg, name + suffix)
    _ok(inspect.signature(function) == inspect.signature(inspect.unwrap(function)))


@dataclass
class _Measured:
    """Minimal measured input whose offset exposes the propagated gradient."""

    nominal: float
    std_dev: float
    offset: float = 1.0

    def __sub__(self, other: float) -> float:
        return self.nominal + self.offset - other


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("companion", [5.0, 5, Fraction(5)])
def test_measured_dispatch(suffix: str, companion: float | Fraction) -> None:
    """Given measured inputs, when number dispatch runs, then propagation remains available."""
    function = getattr(pkg, "lorentz_sigma" + suffix)
    _ok(inspect.signature(function).return_annotation is float)
    nominal, shifted = 4.0, 4.5
    _ok(function(_Measured(3.0, 0.1), companion) == shifted)
    _ok(function(sigma_j=companion, sigma_i=_Measured(3.0, 0.0)) == nominal)
