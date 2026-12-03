# Copyright (c) 2026 Kevin J. Rice
"""Package tests: the functions return the bits of the Rust core; errors carry the C detail."""

from __future__ import annotations

import ast
import importlib
import inspect
import re
import struct
import sys
from pathlib import Path

import pytest
import ricemath_chem_props as pkg

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "ricemath_chem_props"

# Bit patterns come from one run of the C library, which holds the Rust core result bit for
# bit (docs/c-api.md). Each row: name, two argument tuples, f64 bits, f32 bits, as hex of
# the little-endian bytes (f32 bits are the `struct.pack("<f", v)` of the result).
BITS = [
    (
        "cg_tc",
        [(10.0,), (50.0,)],
        ["d7c72b8b00117a40", "f429487f9d248640"],
        ["0488d043", "ec243144"],
    ),
    ("cg_pc", [(1.0,), (2.5,)], ["1f502ca46cd00a41", "dac0a52b03890241"], ["65835648", "19481448"]),
    ("cg_vc", [(0.1,), (0.5,)], ["3c7fc97cf612193f", "7e512745d03d403f"], ["b497c838", "82ee013a"]),
    (
        "cg_tb",
        [(10.0,), (50.0,)],
        ["ea1b7e21dd687d40", "4e97f428a8fb8840"],
        ["e946eb43", "41dd4744"],
    ),
    (
        "cg_tm",
        [(10.0,), (50.0,)],
        ["ab804ef1f37a6d40", "c0de12f7050b7940"],
        ["a0d76b43", "3058c843"],
    ),
    (
        "cg_omega",
        [(1.0,), (2.5,)],
        ["7cec1c2382d3ce3f", "368e2504b4cee53f"],
        ["119c763e", "a0752e3f"],
    ),
    (
        "rackett_volume",
        [(500.0, 4000000.0, 0.27, 300.0), (600.0, 3000000.0, 0.25, 350.0)],
        ["aefc8f1348da1a3f", "674e7ebf7e83223f"],
        ["42d2d638", "f61b1439"],
    ),
    (
        "rackett_volume_ref",
        [(500.0, 0.27, 298.0, 0.0001, 350.0), (600.0, 0.25, 300.0, 0.0002, 400.0)],
        ["feb922f232771c3f", "4b7fbfe7ddaf2d3f"],
        ["97b9e338", "ef7e6d39"],
    ),
    (
        "costald_volume",
        [(500.0, 0.0001, 0.3, 300.0), (600.0, 0.0002, 0.2, 350.0)],
        ["d274cbe693db023f", "0255d96ff515133f"],
        ["9fdc1638", "abaf9838"],
    ),
    (
        "dippr_100",
        [([1.0, 0.5, 0.25, 0.1, 0.05], 300.0), ([1.0, 0.5, 0.25, 0.1, 0.05], 400.0)],
        ["0000009b5a4db841", "01004042612bd341"],
        ["d56ac24d", "0a5b994e"],
    ),
    (
        "dippr_101",
        [([1.0, 0.5, 0.25, 0.1, 0.05], 300.0), ([1.0, 0.5, 0.25, 0.1, 0.05], 400.0)],
        ["328ce33434e32940", "eb37924a28dc2b40"],
        ["a2194f41", "42e15e41"],
    ),
    (
        "dippr_102",
        [([1.0, 0.5, 0.25, 0.1], 300.0), ([1.0, 0.5, 0.25, 0.1], 400.0)],
        ["f57b406a5a4e3140", "0a43567eccfc3340"],
        ["d3728a41", "64e69f41"],
    ),
    (
        "dippr_104",
        [([1.0, 0.5, 0.25, 0.1, 0.05], 300.0), ([1.0, 0.5, 0.25, 0.1, 0.05], 400.0)],
        ["a484e9a2d306f03f", "ff5a5eb91e05f03f"],
        ["9d36803f", "f628803f"],
    ),
    (
        "dippr_105",
        [([1.0, 0.3, 500.0, 0.28], 300.0), ([1.0, 0.3, 500.0, 0.28], 350.0)],
        ["b6b4447827ec2040", "57b3b71da97d1f40"],
        ["3b610741", "48edfb40"],
    ),
    (
        "dippr_106",
        [([1.0, 0.5, 0.25, 0.1, 0.05], 500.0, 300.0), ([1.0, 0.5, 0.25, 0.1, 0.05], 600.0, 400.0)],
        ["aa32dd0430e6e03f", "f78e41ab26d4dc3f"],
        ["8031073f", "35a1e63e"],
    ),
    (
        "dippr_107",
        [([1.0, 0.5, 0.25, 0.1, 0.05], 300.0), ([1.0, 0.5, 0.25, 0.1, 0.05], 400.0)],
        ["d23eade1fffff73f", "4473f1eefffff73f"],
        ["ffffbf3f", "ffffbf3f"],
    ),
    (
        "group_sum",
        [([1.0, 2.0], [3.0, 4.0]), ([2.0, 0.0, 1.0], [0.5, 1.5, 2.5])],
        ["0000000000002640", "0000000000000c40"],
        ["00003041", "00006040"],
    ),
    (
        "joback_tb",
        [(100.0,), (200.0,)],
        ["0000000000a07240", "0000000000e07840"],
        ["00009543", "0000c743"],
    ),
    (
        "joback_tm",
        [(100.0,), (200.0,)],
        ["0000000000d06b40", "0000000000287440"],
        ["00805e43", "0040a143"],
    ),
    (
        "joback_tc",
        [(350.0, 0.3), (400.0, 0.5)],
        ["23b7815a6aeb7b40", "9e6f3898559e7e40"],
        ["535bdf43", "adf2f443"],
    ),
    (
        "joback_pc",
        [(10.0, 0.5), (20.0, 0.8)],
        ["802080b52a372841", "53a1526272730f41"],
        ["56b94149", "929b7b48"],
    ),
    (
        "joback_vc",
        [(100.0,), (200.0,)],
        ["21020ea14acd1e3f", "a72215c616822c3f"],
        ["556af638", "b6106439"],
    ),
    (
        "joback_hf",
        [(10.0,), (20.0,)],
        ["00000000201df340", "00000000208ef540"],
        ["00e99847", "0071ac47"],
    ),
    (
        "joback_gf",
        [(10.0,), (20.0,)],
        ["000000000031ef40", "000000008009f240"],
        ["00887947", "004c9047"],
    ),
    (
        "joback_hvap",
        [(10.0,), (20.0,)],
        ["0000000000b5d840", "00000000803ce140"],
        ["00a8c546", "00e40947"],
    ),
    (
        "joback_hfus",
        [(10.0,), (20.0,)],
        ["0000000000d0c140", "0000000000acd240"],
        ["00800e46", "00609546"],
    ),
    (
        "joback_cp",
        [([10.0, 0.1, 0.0001, 1e-07], 300.0), ([20.0, 0.2, 0.0001, 1e-07], 400.0)],
        ["1904560e2d924740", "bc74931804c65d40"],
        ["69913c42", "2130ee42"],
    ),
    (
        "joback_viscosity",
        [(46.0, [500.0, 20.0], 300.0), (60.0, [600.0, 30.0], 350.0)],
        ["d4f58e5372d50a41", "6879a2b97f660042"],
        ["93ab5648", "fe330350"],
    ),
]
KEY = "BQJCRHHNABKAKU-KBQPJGBKSA-N"
ERRORS = [
    ("cg_tc", (-1.0,), pkg.InvalidInputError, (257, "sum", 0)),
    ("rackett_volume", (0.0, 4e6, 0.27, 300.0), pkg.InvalidInputError, (257, "tc", 0)),
    ("dippr_106", ([1.0] * 5, 300.0, 400.0), pkg.InvalidInputError, (769, "t", 2)),
    ("group_sum", ([1.0], [1.0, 2.0]), pkg.InvalidInputError, (769, "values", 2)),
    ("joback_tc", (-1.0, 1.0), pkg.InvalidInputError, (257, "tb", 0)),
    ("joback_pc", (1.0, float("nan")), pkg.InvalidInputError, (513, "sum", 1)),
]


def _ok(cond: object) -> None:
    """Fail the test when `cond` is false."""
    if not cond:
        raise AssertionError


def _bits(value: float, *, f32: bool) -> str:
    return struct.pack("<f" if f32 else "<d", value).hex()


@pytest.mark.parametrize(("name", "args", "f64", "f32"), BITS)
def test_bits_of_the_core(name: str, args: list, f64: list, f32: list) -> None:
    """Both entries of a function return the recorded bits for two inputs."""
    for call_args, want64, want32 in zip(args, f64, f32, strict=True):
        _ok(_bits(getattr(pkg, name)(*call_args), f32=False) == want64)
        _ok(_bits(getattr(pkg, name + "_f32")(*call_args), f32=True) == want32)


def test_is_inchikey() -> None:
    """`is_inchikey` answers a bool for both entries."""
    for fn in (pkg.is_inchikey, pkg.is_inchikey_f32):
        _ok(fn(KEY) is True)
        _ok(fn("not-a-key") is False)


@pytest.mark.parametrize(("name", "args", "cls", "want"), ERRORS)
def test_error_carries_c_detail(
    name: str,
    args: tuple,
    cls: type,
    want: tuple[int, str, int],
) -> None:
    """A failing call raises the class with the status, name, reason and position of the C call."""
    for fn in (getattr(pkg, name), getattr(pkg, name + "_f32")):
        with pytest.raises(cls) as info:
            fn(*args)
        err = info.value
        _ok(isinstance(err, ValueError))
        _ok((err.status, err.name, err.position) == want)
        _ok((err.kind, err.kind_name) == (1, "invalid_input"))
        _ok(err.reason)
        _ok(err.expected is None)


def test_wrong_array_length_is_refused() -> None:
    """A fixed array of the wrong length never reaches C."""
    with pytest.raises(ValueError, match="exactly 4"):
        pkg.joback_cp([1.0], 300.0)


def _pyi_signatures() -> dict[str, list[str]]:
    tree = ast.parse((PACKAGE / "__init__.pyi").read_text())
    return {
        node.name: [a.arg for a in node.args.args]
        for node in tree.body
        if isinstance(node, ast.FunctionDef)
    }


def test_stub_matches_all() -> None:
    """Every name of `__all__` is in the stub; functions have the same parameter names."""
    tree = ast.parse((PACKAGE / "__init__.pyi").read_text())
    stub_names = (
        set(_pyi_signatures())
        | {n.name for n in tree.body if isinstance(n, ast.ClassDef)}
        | {
            n.target.id
            for n in tree.body
            if isinstance(n, ast.AnnAssign) and isinstance(n.target, ast.Name)
        }
    )
    signatures = _pyi_signatures()
    for name in pkg.__all__:
        _ok(name in stub_names)
        obj = getattr(pkg, name)
        if inspect.isfunction(obj):
            _ok(list(inspect.signature(obj).parameters) == signatures[name])


def test_version_is_cargo_version() -> None:
    """`__version__` equals the version of `Cargo.toml`."""
    text = (ROOT / "Cargo.toml").read_text()
    match = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    if match is None:
        raise AssertionError
    _ok(pkg.__version__ == match.group(1))


def test_missing_library_fails_import(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A `RICEMATH_CHEM_PROPS_LIB` path that does not exist makes the import fail."""
    monkeypatch.setenv("RICEMATH_CHEM_PROPS_LIB", str(tmp_path / "none.so"))
    for name in [n for n in sys.modules if n.startswith("ricemath_chem_props")]:
        monkeypatch.delitem(sys.modules, name)
    with pytest.raises(OSError, match="C library not found") as info:
        importlib.import_module("ricemath_chem_props")
    _ok(type(info.value).__name__ == "LibraryNotFoundError")
