# Copyright (c) 2026 Kevin J. Rice
"""Replay the expansion references through the Python interfaces."""

from collections.abc import Iterator
from pathlib import Path

import pytest
from pyrmathchemprops import _functions

ROOT = Path(__file__).resolve().parents[2]


def rows() -> Iterator[tuple[str, list[object], float, float, list[object]]]:
    """Read generated references in place, without copying their values."""
    for group in ("inverse", "mixture"):
        for line in (ROOT / "tests/data" / f"{group}.tsv").read_text().splitlines():
            if line.startswith("#"):
                continue
            f = line.split("\t")
            name = f[0]
            if group == "inverse":
                p = [float(v) for v in f[1].split()]
                n = 4 if name.startswith(("wagner", "dippr_102", "dippr_105")) else 5
                args = [p[:n], *p[n:], *map(float, f[3:])]
                expected = float(f[2])
                tolerance = 1e-8 * expected
                bad = [*args[:-2], 0.0, args[-1]]
            else:
                args = (
                    [[float(v) for v in s.split()] for s in f[1:3]]
                    if name.startswith("kay")
                    else [float(v) for v in f[1:] if v != "-"][:-1]
                )
                expected = float(f[4])
                tolerance = 4 * 2**-52 * max(abs(expected), 1e-300)
                bad = [([] if name.startswith("kay") else -1.0), *args[1:]]
            yield name, args, expected, tolerance, bad


@pytest.mark.parametrize(("name", "args", "expected", "tolerance", "bad"), list(rows()))
def test_reference_and_error(
    name: str, args: list[object], expected: float, tolerance: float, bad: list[object]
) -> None:
    """Given each reference, when Python calls C, then its value and invalid error agree."""
    got = _functions.FUNCTIONS[name](*args)
    if abs(got - expected) > tolerance:
        raise AssertionError((name, got, expected))
    with pytest.raises(ValueError, match="invalid_input"):
        _functions.FUNCTIONS[name](*bad)
