# Copyright (c) 2026 Kevin J. Rice
"""The import of the package must not turn the GIL on again in a free-threaded Python."""

from __future__ import annotations

import asyncio
import json
import os
import sys
import sysconfig
from pathlib import Path

PROBE = Path(__file__).with_name("gil_probe.py")


def _require(condition: object, message: str = "check failed") -> None:
    """Raise when a condition is false."""
    if not condition:
        raise AssertionError(message)


def verdict(state: dict[str, bool], *, free_threaded: bool) -> str:
    """Return an empty text when the pair of values is right, else the fault."""
    if free_threaded:
        if state["before"] or state["after"]:
            return f"free-threaded Python, the lock is on: {state}"
        return ""
    if state["before"] != state["after"]:
        return f"the import changed the lock: {state}"
    return ""


async def _run_probe() -> bytes:
    """Run the probe in a fresh process; bound its runtime."""
    process = await asyncio.create_subprocess_exec(
        sys.executable,
        str(PROBE),
        env={**os.environ, "PYTHONPATH": str(PROBE.parent.parent)},
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    try:
        stdout, stderr = await asyncio.wait_for(process.communicate(), timeout=30)
    finally:
        if process.returncode is None:
            process.kill()
            await process.wait()
    _require(process.returncode == 0, repr(stderr))
    return stdout


def test_import_keeps_the_lock_state() -> None:
    """Compare the two values of a fresh process."""
    state = json.loads(asyncio.run(_run_probe()).decode().strip().splitlines()[-1])
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    _require(verdict(state, free_threaded=free) == "")


def test_verdict_finds_a_wrong_pair() -> None:
    """A wrong pair gives a fault in each kind of Python."""
    off_on, on_off = {"before": False, "after": True}, {"before": True, "after": False}
    on_on, off_off = {"before": True, "after": True}, {"before": False, "after": False}
    _require(verdict(off_on, free_threaded=False) != "")
    _require(verdict(on_off, free_threaded=False) != "")
    _require(verdict(on_on, free_threaded=True) != "")
    _require(verdict(off_on, free_threaded=True) != "")
    _require(verdict(on_on, free_threaded=False) == "")
    _require(verdict(off_off, free_threaded=True) == "")
