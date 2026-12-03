# Copyright (c) 2026 Kevin J. Rice
"""Compare concurrent public calls with serial results over every native replay row."""

from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_chem_props as pkg

from .test_replay import (
    FUNCTIONS,
    ReplayRow,
    _call_arguments,
    _require,
    _result_bits,
    read_rows,
)

MAX_SECONDS = 20


def _outcome(row: ReplayRow) -> tuple[object, ...]:
    """Capture result bits or the exception class and all copied C detail fields."""
    function = getattr(pkg, row.name + ("_f32" if row.precision == "f32" else ""))
    try:
        return ("value", _result_bits(function(*_call_arguments(row))))
    except pkg.ChemPropsError as error:
        return (type(error), *sorted(vars(error).items()))


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when all rows run four times, then serial bits and errors match."""
    start = monotonic()
    rows, count = read_rows()
    _require(len(rows) == count and count > 0)
    for precision in ("f64", "f32"):
        _require(
            {row.name for row in rows if row.precision == precision}
            == set(FUNCTIONS) - {"is_inchikey"},
        )
    serial = [_outcome(row) for row in rows]
    _require(any(outcome[0] == "value" for outcome in serial))
    _require(any(outcome[0] != "value" for outcome in serial))
    # The C library has no state; each call makes its own detail struct.
    # ctypes.CDLL releases the Python lock during C calls.
    with ThreadPoolExecutor(max_workers=8) as executor:
        for index, actual in enumerate(executor.map(_outcome, rows * 4)):
            row_index = index % count
            _require(actual == serial[row_index], str(rows[row_index]))
    _require(monotonic() - start < MAX_SECONDS, "Thread replay exceeded 20 seconds")
