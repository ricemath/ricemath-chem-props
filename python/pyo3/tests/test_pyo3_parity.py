# Copyright (c) 2026 Kevin J. Rice
"""Parity of the pyo3 module with the ctypes layer: names, signatures, results, error classes.

The gate builds the module and sets `RICEMATH_CHEM_PROPS_PYO3_DIR` to the folder that holds
`_native_pyo3.abi3.so`. The package itself is imported over ctypes (the module is not in the
package folder), so `pyrmathchemprops._functions` is the reference of each comparison.
"""

from __future__ import annotations

import array
import ast
import asyncio
import functools
import inspect
import math
import os
import re
import shutil
import struct
import sys
from pathlib import Path
from typing import TYPE_CHECKING

import pyrmathchemprops
import pytest
from pyrmathchemprops import _functions
from pyrmathchemprops._native import PROTOTYPES

if TYPE_CHECKING:
    from collections.abc import Callable
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[3]
PACKAGE = ROOT / "python/pyrmathchemprops"
NAMES = sorted(_functions.FUNCTIONS)
RECORDS = ROOT / "tests/fixtures/records.tsv"
REAL_SETS = (math.nan, 0.0, -1.0, 1.0, 0.5, 300.0)
# The classes whose raising is a compared outcome; every ChemPropsError is a subclass of one.
CAUGHT = (ArithmeticError, LookupError, TypeError, ValueError, pyrmathchemprops.ChemPropsError)


def _ok(cond: object) -> None:
    """Fail the test when `cond` is false."""
    if not cond:
        raise AssertionError


def _outcome(call: Callable[[], object]) -> tuple[str, object]:
    """Return ("ok", bits of the value) or ("error", class name and its base names)."""
    try:
        value = call()
    except CAUGHT as error:
        return "error", tuple(base.__name__ for base in type(error).__mro__)
    if isinstance(value, float):
        return "ok", struct.pack("<d", value)
    return "ok", value


def _arguments(name: str, real: float) -> list[object]:
    """Arguments of `name` with every real and every array item equal to `real`."""
    kinds, _ = PROTOTYPES[name.removesuffix("_f32")]
    args: list[object] = []
    for kind in kinds:
        if kind == "real":
            args.append(real)
        elif kind == "slice":
            args.append([real, real])
        elif kind == "text":
            args.append(str(real))
        elif kind != "record":
            args.append([real] * int(kind[1:]))
    return args


def _record_lines() -> list[str]:
    """Return the record lines of the generated fixture (the text after the tab)."""
    lines = RECORDS.read_text(encoding="utf-8").splitlines()
    return [line.split("\t", 1)[1] for line in lines if "\t" in line and not line.startswith("#")]


def test_public_names_and_signatures_match(native: ModuleType) -> None:
    """Scenario 'public names and signatures match'."""
    for name in NAMES:
        theirs = inspect.signature(_functions.FUNCTIONS[name]).parameters.values()
        ours = inspect.signature(getattr(native, name)).parameters.values()
        _ok(
            [(p.name, p.default, p.kind) for p in ours]
            == [(p.name, p.default, p.kind) for p in theirs],
        )
    _ok(set(NAMES) <= set(dir(native)))


@pytest.mark.parametrize("name", NAMES)
def test_functions_raise_the_same_error_classes(native: ModuleType, name: str) -> None:
    """Scenario 'functions raise the same error classes', with equal results bit for bit."""
    if PROTOTYPES[name.removesuffix("_f32")][0][0] == "record":
        return
    for real in REAL_SETS:
        args = _arguments(name, real)
        theirs = _outcome(lambda args=args: _functions.FUNCTIONS[name](*args))
        ours = _outcome(lambda args=args: getattr(native, name)(*args))
        _ok(ours == theirs)
    short = _outcome(getattr(native, name))
    _ok(short == _outcome(_functions.FUNCTIONS[name]))


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_records_parse_and_evaluate_alike(native: ModuleType, suffix: str) -> None:
    """Records: the same fields, values and error classes, including a blank record."""
    parse_c = _functions.FUNCTIONS["parse_record" + suffix]
    parse_o = getattr(native, "parse_record" + suffix)
    eval_c = _functions.FUNCTIONS["record_eval" + suffix]
    eval_o = getattr(native, "record_eval" + suffix)
    for line in [*_record_lines(), "", "# comment", "not a record"]:
        theirs = _outcome(functools.partial(parse_c, line))
        ours = _outcome(functools.partial(parse_o, line))
        _ok(ours[0] == theirs[0])
        if theirs[0] == "error":
            _ok(ours == theirs)
            continue
        c_rec, o_rec = parse_c(line), parse_o(line)
        if not isinstance(c_rec, _functions.Record):
            raise AssertionError
        fields = ("present", "form", "count", "tmin", "tmax")
        _ok([getattr(o_rec, f) for f in fields] == [getattr(c_rec, f) for f in fields])
        _ok(list(o_rec.coefficients) == list(c_rec.coefficients))
        for t in (c_rec.tmin, (c_rec.tmin + c_rec.tmax) / 2, c_rec.tmax + 1.0, math.nan):
            _ok(
                _outcome(lambda o=o_rec, t=t: eval_o(o, t))
                == _outcome(lambda c=c_rec, t=t: eval_c(c, t)),
            )
    _ok(
        _outcome(lambda: eval_o(native.Record(), 1.0))
        == _outcome(lambda: eval_c(_functions.Record(), 1.0)),
    )
    _ok(_outcome(lambda: eval_o(object(), 1.0)) == _outcome(lambda: eval_c(object(), 1.0)))


def _buffers(values: list[float]) -> list[object]:
    """Return the same values as bytes-like, array and memoryview inputs of f64 and of f32."""
    doubles, floats = array.array("d", values), array.array("f", values)
    return [
        values,
        bytes(array.array("B", [int(v) % 256 for v in values])),
        doubles,
        floats,
        memoryview(doubles),
        memoryview(floats),
        memoryview(doubles)[::2],
        array.array("i", [int(v) for v in values]),
        array.array("d"),
        b"",
    ]


@pytest.mark.parametrize("name", ["group_sum", "group_sum_f32", "dippr_100", "dippr_100_f32"])
def test_buffer_protocol_inputs(native: ModuleType, name: str) -> None:
    """Scenario 'buffer protocol inputs': results bit for bit, and the same errors."""
    ours, theirs = getattr(native, name), _functions.FUNCTIONS[name]
    for size in (0, 1, 4, 5, 10):
        values = [float(i + 1) / 3 for i in range(size)]
        for first in _buffers(values):
            for second in _buffers(values):
                args = [first, second] if name.startswith("group_sum") else [first, 300.0]
                _ok(_outcome(lambda a=args: ours(*a)) == _outcome(lambda a=args: theirs(*a)))


def test_no_unsafe_and_no_numpy() -> None:
    """Scenario 'no unsafe and no numpy'."""
    for source in (ROOT / "python/pyo3/src").rglob("*.rs"):
        _ok(not re.search(r"\bunsafe\b", source.read_text(encoding="utf-8")))
    _ok("numpy" not in (ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))


async def _python(*args: str, env: dict[str, str]) -> str:
    pipe = asyncio.subprocess.PIPE
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        "-I",
        *args,
        stdout=pipe,
        stderr=pipe,
        env=env,
    )
    output, errors = await asyncio.wait_for(process.communicate(), timeout=30)
    if process.returncode != 0:
        raise AssertionError(errors.decode())
    return output.decode().strip()


PROBE = (
    "import sys; sys.path.insert(0, sys.argv[1]); import pyrmathchemprops as p; "
    "print(p.cg_tc.__module__, '-', "
    "p.InvalidInputError.__module__, p.Record.__module__, p.__version__ != '')"
)


def test_package_picks_pyo3_first_else_ctypes(native: ModuleType, tmp_path: Path) -> None:
    """Scenario 'package picks pyo3 first, else ctypes'."""
    env = {k: v for k, v in os.environ.items() if k != "PYTHONPATH"}
    plain = tmp_path / "plain"
    shutil.copytree(
        PACKAGE,
        plain / "pyrmathchemprops",
        ignore=shutil.ignore_patterns("__pycache__"),
    )
    theirs = asyncio.run(_python("-c", PROBE, str(plain), env=env))
    _ok(theirs.split()[0] == "pyrmathchemprops._functions")
    _ok(theirs.split()[2] == "pyrmathchemprops._errors")
    both = tmp_path / "both"
    shutil.copytree(plain, both)
    shutil.copy(native.__file__ or "", both / "pyrmathchemprops" / Path(native.__file__ or "").name)
    # The pyo3 route needs no C library at all.
    env["RICEMATH_CHEM_PROPS_LIB"] = str(tmp_path / "none.so")
    ours = asyncio.run(_python("-c", PROBE, str(both), env=env))
    # Number forms must use the compiled module's C exports even with an invalid C override.
    forms = (
        "import sys; sys.path.insert(0, sys.argv[1]); "
        "import pyrmathchemprops as p; from fractions import Fraction; "
        "assert p.lorentz_sigma(3, 4) == Fraction(7, 2); "
        "assert p.joback_tb(20) == p.joback_tb(20.0); "
        "print('compiled number forms')"
    )
    _ok(asyncio.run(_python("-c", forms, str(both), env=env)) == "compiled number forms")
    _ok(ours.split()[0] == "pyrmathchemprops._native_pyo3")
    _ok(ours.split()[2:4] == ["pyrmathchemprops._native_pyo3", "pyrmathchemprops._native_pyo3"])
    _ok(ours.split()[4] == "True")


def _stub_functions(path: Path) -> dict[str, list[str]]:
    """Return function name -> parameter names of a stub file."""
    tree = ast.parse(path.read_text(encoding="utf-8"))
    return {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }


def test_stubs_match_the_module(native: ModuleType) -> None:
    """Scenario 'stubs match the module'."""
    for stub in (PACKAGE / "_native_pyo3.pyi", PACKAGE / "__init__.pyi"):
        declared = _stub_functions(stub)
        for name in NAMES:
            params = list(inspect.signature(getattr(native, name)).parameters)
            _ok(declared.get(name) == params)
    hooks = _stub_functions(PACKAGE / "_native_pyo3.pyi")
    for name in ("raise_status", "raise_core_error"):
        _ok(hooks[name] == list(inspect.signature(getattr(native, name)).parameters))
