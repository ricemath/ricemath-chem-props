# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture result through the public Python package."""

from __future__ import annotations

import importlib
import ctypes
import os
import struct
import sysconfig
from dataclasses import dataclass
from pathlib import Path
from unittest.mock import patch

import pyrmathchemprops as pkg
import pytest

# Set by the gate wheel step: the installed wheel must use the compiled pyo3 module.
EXPECT_PYO3 = "RICEMATH_CHEM_PROPS_EXPECT_PYO3"

# In wasm/src/lib.rs function-number order. Each entry names the public package
# function, its flat argument layout, and the integer positions in that layout.
# A zero consumes a scalar; a positive size consumes one fixed array. Special
# layouts handle byte strings, group slices, and the numeric Record structure.
FUNCTIONS: dict[str, tuple[tuple[int, ...] | str, tuple[int, ...]]] = {
    "is_inchikey": ("text", ()),
    "cg_tc": ((0,), ()),
    "cg_pc": ((0,), ()),
    "cg_vc": ((0,), ()),
    "cg_tb": ((0,), ()),
    "cg_tm": ((0,), ()),
    "cg_omega": ((0,), ()),
    "rackett_volume": ((0, 0, 0, 0), ()),
    "rackett_volume_ref": ((0, 0, 0, 0, 0), ()),
    "costald_volume": ((0, 0, 0, 0), ()),
    "dippr_100": ((5, 0), ()),
    "dippr_101": ((5, 0), ()),
    "dippr_102": ((4, 0), ()),
    "dippr_104": ((5, 0), ()),
    "dippr_105": ((4, 0), ()),
    "dippr_106": ((5, 0, 0), ()),
    "dippr_107": ((5, 0), ()),
    "group_sum": ("groups", (0,)),
    "joback_tb": ((0,), ()),
    "joback_tm": ((0,), ()),
    "joback_tc": ((0, 0), ()),
    "joback_pc": ((0, 0), ()),
    "joback_vc": ((0,), ()),
    "joback_hf": ((0,), ()),
    "joback_gf": ((0,), ()),
    "joback_hvap": ((0,), ()),
    "joback_hfus": ((0,), ()),
    "joback_cp": ((4, 0), ()),
    "joback_viscosity": ((0, 2, 0), ()),
    "lydersen_tc": ((0, 0), ()),
    "lydersen_pc": ((0, 0), ()),
    "lydersen_vc": ((0,), ()),
    "nasa7_cp_r": ((7, 0), ()),
    "nasa7_h_rt": ((7, 0), ()),
    "nasa7_s_r": ((7, 0), ()),
    "nasa9_cp_r": ((9, 0), ()),
    "nasa9_h_rt": ((9, 0), ()),
    "nasa9_s_r": ((9, 0), ()),
    "shomate_cp": ((8, 0), ()),
    "shomate_enthalpy": ((8, 0), ()),
    "shomate_entropy": ((8, 0), ()),
    "letsou_stiel_viscosity": ((0, 0, 0, 0, 0), ()),
    "chapman_enskog_viscosity": ((0, 0, 0, 0), ()),
    "sato_riedel_conductivity": ((0, 0, 0, 0), ()),
    "eucken_conductivity": ((0, 0, 0), ()),
    "eucken_modified_conductivity": ((0, 0, 0), ()),
    "antoine_pressure": ((0, 0, 0, 0), ()),
    "antoine_temperature": ((0, 0, 0, 0), ()),
    "wagner_pressure": ((4, 0, 0, 0), ()),
    "wagner36_pressure": ((4, 0, 0, 0), ()),
    "lee_kesler_pressure": ((0, 0, 0, 0), ()),
    "ambrose_walton_pressure": ((0, 0, 0, 0), ()),
    "acentric_factor": ((0, 0), ()),
    "lee_kesler_acentric": ((0, 0, 0), ()),
    "watson_enthalpy": ((0, 0, 0, 0, 0), ()),
    "pitzer_enthalpy": ((0, 0, 0), ()),
    "riedel_enthalpy": ((0, 0, 0), ()),
    "chen_enthalpy": ((0, 0, 0), ()),
    "parse_record": ("text", ()),
    "record_eval": ("record", (0, 1, 2)),
}
FUNCTION_NAMES = tuple(FUNCTIONS)
HEX_WORD_LENGTH = 16
WORD_BYTES = 8
RECORD_ARGUMENTS = 14


def _require(condition: object, message: str = "Replay check failed") -> None:
    """Fail with a useful message without changing the package's error handling."""
    if not condition:
        raise AssertionError(message)


@dataclass(frozen=True)
class ReplayRow:
    """One decoded native call, reusable by concurrent replay tests."""

    precision: str
    name: str
    case: str
    arguments: tuple[float, ...]
    bits: tuple[str, ...]
    status: int
    detail: str


def _hex_list(text: str) -> tuple[str, ...]:
    """Decode the empty-list marker and validate f64 bit patterns."""
    if text == "-":
        return ()
    words = tuple(text.split(","))
    _require(
        all(
            len(word) == HEX_WORD_LENGTH and len(bytes.fromhex(word)) == WORD_BYTES
            for word in words
        ),
        "Malformed f64 bits",
    )
    return words


def decode_line(line: str) -> ReplayRow:
    """Decode one R line without rounding the f64-encoded f32 arguments."""
    tag, precision, number, case, arguments, results, status, detail = line.split("\t")
    _require(tag == "R" and precision in {"f64", "f32"}, f"Bad replay line: {line!r}")
    index = int(number)
    _require(0 <= index < len(FUNCTION_NAMES), f"No table entry for function {number}")
    return ReplayRow(
        precision,
        FUNCTION_NAMES[index],
        case,
        tuple(struct.unpack(">d", bytes.fromhex(word))[0] for word in _hex_list(arguments)),
        _hex_list(results),
        int(status),
        detail,
    )


def read_rows() -> tuple[list[ReplayRow], int]:
    """Read the required native results and their END count; never skip absent input."""
    path = os.environ.get("RICEMATH_CHEM_PROPS_RESULTS")
    if not path:
        msg = "RICEMATH_CHEM_PROPS_RESULTS must name the native fixture results"
        raise AssertionError(msg)
    lines = Path(path).read_text(encoding="utf-8").splitlines()
    _require(lines and lines[-1].startswith("END "), "Missing END count")
    tag, count = lines[-1].split()
    _require(tag == "END")
    return [decode_line(line) for line in lines[:-1]], int(count)


def _call_arguments(row: ReplayRow) -> tuple[object, ...]:
    """Group flat native arguments into the public Python signature."""
    layout, integers = FUNCTIONS[row.name]
    args = list(row.arguments)
    for index in integers:
        args[index] = int(args[index])
    if layout == "text":
        return (bytes(int(value) for value in args).decode("utf-8"),)
    if layout == "groups":
        count = int(args[0])
        return (args[1 : count + 1], args[count + 1 :])
    if layout == "record":
        _require(len(args) == RECORD_ARGUMENTS)
        record = pkg.Record()
        record.present, record.form, record.count = (int(value) for value in args[:3])
        record.tmin, record.tmax = args[3:5]
        # The pyo3 getter returns a copy: change it, then set it back (ctypes takes it too).
        coefficients = record.coefficients
        if isinstance(coefficients, ctypes.Array):
            coefficients[:] = args[5:13]
        else:
            record.coefficients = args[5:13]
        return (record, args[13])
    if not isinstance(layout, tuple):
        msg = f"Unknown argument layout for {row.name}: {layout}"
        raise TypeError(msg)
    grouped: list[object] = []
    offset = 0
    for size in layout:
        grouped.append(args[offset : offset + size] if size else args[offset])
        offset += size or 1
    _require(offset == len(args), f"Wrong argument layout for {row.name}")
    return tuple(grouped)


def _result_bits(result: object) -> tuple[str, ...]:
    """Flatten a Record or scalar into native f64 bit patterns, including signed zero."""
    if isinstance(result, pkg.Record):
        values = (
            result.present,
            result.form,
            result.count,
            result.tmin,
            result.tmax,
            *result.coefficients,
        )
    else:
        values = (result,)
    return tuple(struct.pack(">d", value).hex() for value in values)


def compare_call(row: ReplayRow) -> str | None:
    """Replay one call; return a diagnostic on any status, detail, or bit difference."""
    function = getattr(pkg, row.name + ("_f32" if row.precision == "f32" else ""))
    status, detail, bits = 0, "-", ()
    try:
        bits = _result_bits(function(*_call_arguments(row)))
    except pkg.ChemPropsError as error:
        status, detail = error.status, error.name or "-"
    if (status, detail, bits) == (row.status, row.detail, row.bits):
        return None
    return (
        f"{row.precision} {row.name} case {row.case}: "
        f"native status={row.status} detail={row.detail!r} bits={row.bits}; "
        f"Python status={status} detail={detail!r} bits={bits}"
    )


def test_fixture_rows_replay() -> None:
    """Given native rows, when replayed, then status, result bits and detail match."""
    rows, _ = read_rows()
    differences = []
    for row in rows:
        difference = compare_call(row)
        if difference is not None:
            differences.append(difference)
    _require(not differences, f"{len(differences)} differences:\n" + "\n".join(differences[:10]))


def test_every_function_covered() -> None:
    """Given native rows, when counted, then every function is mapped and END agrees."""
    rows, count = read_rows()
    _require(len(rows) == count and count > 0, f"END says {count}; decoded {len(rows)} R lines")
    # is_inchikey (number 0) has no fixture row; package tests cover both twins.
    expected = set(FUNCTIONS) - {"is_inchikey"}
    for precision in ("f64", "f32"):
        seen = {row.name for row in rows if row.precision == precision}
        _require(
            seen == expected,
            f"{precision} coverage: missing={expected - seen}, extra={seen - expected}",
        )
    for name in FUNCTIONS:
        _require(callable(getattr(pkg, name)) and callable(getattr(pkg, name + "_f32")))


def test_missing_results_fails() -> None:
    """Given no results variable, when either replay test runs, then it fails by name."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_CHEM_PROPS_RESULTS", None)
        for test in (test_fixture_rows_replay, test_every_function_covered):
            try:
                test()
            except AssertionError as error:
                _require("RICEMATH_CHEM_PROPS_RESULTS" in str(error))
            else:
                msg = "Missing results did not fail"
                raise AssertionError(msg)


@pytest.mark.skipif(not os.environ.get(EXPECT_PYO3), reason=f"{EXPECT_PYO3} is not set")
def test_package_uses_the_pyo3_module() -> None:
    """Given the installed wheel, when the package is imported, then pyo3 serves every call."""
    native = importlib.import_module("pyrmathchemprops._native_pyo3")
    suffix = Path(str(native.__file__)).suffix
    _require(suffix in {".so", ".pyd"}, f"pyrmathchemprops._native_pyo3 is not compiled: {native}")
    installed = Path(sysconfig.get_paths()["platlib"]).resolve()
    _require(Path(str(native.__file__)).resolve().is_relative_to(installed), "module not installed")
    _require(vars(pkg)["_backend"] is native, "backend is not pyo3")
    _require(struct.pack("d", pkg.cg_tc(2.0)) == struct.pack("d", native.cg_tc(2.0)))
    for name in FUNCTIONS:
        for twin in (name, name + "_f32"):
            wrapped = getattr(pkg, twin)
            original = getattr(wrapped, "__wrapped__", wrapped)
            _require(original is getattr(native, twin), f"{twin} does not use pyo3")
    _require(pkg.ChemPropsError is native.ChemPropsError, "error classes are not the pyo3 ones")
