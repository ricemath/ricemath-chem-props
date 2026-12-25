# Copyright (c) 2026 Kevin J. Rice
"""Four threads over the replay rows give the serial bits; the import keeps the GIL off."""

from __future__ import annotations

import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import pytest

from .test_replay import _require, read_rows
from .test_threads import MAX_SECONDS, _outcome

THREADS = 4
ROUNDS = 4
GIL_PROBE = (
    "import sys\n"
    "before = sys._is_gil_enabled()\n"
    "import pyrmathchemprops\n"
    "print(before, sys._is_gil_enabled())\n"
)


def test_four_threads_equal_serial_bits() -> None:
    """Given four threads, when all rows run several times, then each result equals the serial one."""
    start = monotonic()
    rows, count = read_rows()
    _require(len(rows) == count and count > 0)
    serial = [_outcome(row) for row in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as executor:
        for index, actual in enumerate(executor.map(_outcome, rows * ROUNDS)):
            row_index = index % count
            _require(actual == serial[row_index], str(rows[row_index]))
    _require(monotonic() - start < MAX_SECONDS, "Four-thread replay exceeded 20 seconds")


async def _probe() -> tuple[int | None, bytes, bytes]:
    """Run the probe in a new interpreter with the paths of this one; bound its runtime."""
    env = {**os.environ, "PYTHONPATH": os.pathsep.join(sys.path)}
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        "-c",
        GIL_PROBE,
        env=env,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    try:
        out, err = await asyncio.wait_for(process.communicate(), timeout=60)
    finally:
        if process.returncode is None:
            process.kill()
            await process.wait()
    return process.returncode, out, err


def test_import_keeps_the_gil_off() -> None:
    """Given a Python with the GIL off, when the package is imported, then the GIL stays off."""
    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or check():
        pytest.skip("this Python has no switched-off GIL")
    code, out, err = asyncio.run(_probe())
    _require(code == 0, err.decode())
    _require(out.split() == [b"False", b"False"], out.decode())
