# Copyright (c) 2026 Kevin J. Rice
"""Part 2 bindings preserve Rust core results and C error details."""

from __future__ import annotations

import struct

import pyrmathchemprops as pkg
import pytest
from pyrmathchemprops._errors import check
from pyrmathchemprops._native import Detail

# Invented caller inputs, not property data.
A7 = [3.0, 0.001, -0.000002, 0.000000003, -0.000000000001, 100.0, 2.0]
A9 = [100.0, -2.0, *A7[:5], 20.0, 1.0]
C8 = [20.0, 2.0, -1.0, 0.5, 0.01, -3.0, 4.0, 5.0]
COEF = [-7.0, 1.5, -2.0, -3.0]


NASA7_INPUTS = [(A7, 300.0), (A7, 700.0)]

NASA9_INPUTS = [(A9, 300.0), (A9, 700.0)]

SHOMATE_INPUTS = [(C8, 300.0), (C8, 700.0)]

# Hex bytes recorded in one direct C-library run of the Rust core, independently of
# the Python factory. Each pair is f64:f32; f32 uses struct.pack("<f", value).
BITS = {
    "lydersen_tc": (
        [(300.0, 0.25), (400.0, 0.5)],
        "84ab093bd4d97840:a2cec643 6404928e89997e40:4cccf443",
    ),
    "lydersen_pc": (
        [(44.0, 1.0), (60.0, 2.0)],
        "507e51536bf14241:5b8b174a 0eb08a4811f13041:8a888749",
    ),
    "lydersen_vc": ([(20.0,), (100.0,)], "681d554d10750f3f:82a87b38 d2fbc6d79e59223f:f7cc1239"),
    "nasa7_cp_r": (NASA7_INPUTS, "ec2fbb270f8b0940:79584c40 a779c7293a120c40:d1916040"),
    "nasa7_h_rt": (NASA7_INPUTS, "1f95751224890b40:21495c40 0de55b73dc000b40:e4065840"),
    "nasa7_s_r": (NASA7_INPUTS, "0cd11c96a8583340:45c59a41 a02f80696e253640:732bb141"),
    "nasa9_cp_r": (NASA9_INPUTS, "36cfaf71ae7f0940:74fd4b40 6deded31cb0c0c40:5a666040"),
    "nasa9_h_rt": (NASA9_INPUTS, "35205a3bdb160940:dab64840 5738e0870df00940:6c804f40"),
    "nasa9_s_r": (NASA9_INPUTS, "582e8b15395a3240:c9d19241 365971f822263540:1831a941"),
    "shomate_cp": (SHOMATE_INPUTS, "83e6afdf75a23440:af13a541 7f6b44a7161a3540:b5d0a841"),
    "shomate_enthalpy": (SHOMATE_INPUTS, "dcb8b2319c38ffbf:e2c4f9bf fe60f771c9901940:4c86cc40"),
    "shomate_entropy": (SHOMATE_INPUTS, "212d21bb549333c0:a69a9cc1 0473ca9992e7febf:953cf7bf"),
    "letsou_stiel_viscosity": (
        [(640.0, 3200000.0, 0.2, 44.0, 400.0), (700.0, 4000000.0, 0.3, 60.0, 450.0)],
        "a5d7675648be223f:43f21539 f72a368672952a3f:94ab5439",
    ),
    "chapman_enskog_viscosity": (
        [(44.0, 3.5, 200.0, 300.0), (60.0, 4.0, 250.0, 500.0)],
        "4a9166e35ffaf33e:ffd29f37 d1017fe746c3f93e:371ace37",
    ),
    "sato_riedel_conductivity": (
        [(640.0, 350.0, 44.0, 400.0), (700.0, 400.0, 60.0, 700.0)],
        "a9d7d5772e65c33f:74291b3e 1b1f3dfc23a39e3f:2019f53c",
    ),
    "eucken_conductivity": (
        [(44.0, 20.0, 1e-05), (60.0, 30.0, 2e-05)],
        "012e10f43f04823f:ff21103c 2725ed3e21a0903f:0a01853c",
    ),
    "eucken_modified_conductivity": (
        [(44.0, 20.0, 1e-05), (60.0, 30.0, 2e-05)],
        "f5f54ced4d23833f:6f1a193c 84297fbf418a923f:0e52943c",
    ),
    "antoine_pressure": (
        [(8.0, 1500.0, -20.0, 300.0), (8.0, 1500.0, -20.0, 400.0)],
        "08d778575a767b40:d3b2db43 a3e45880300cc640:84613046",
    ),
    "antoine_temperature": (
        [(8.0, 1500.0, -20.0, 1000.0), (8.0, 1500.0, -20.0, 10000.0)],
        "0000000000007440:0000a043 0000000000b07840:0080c543",
    ),
    "wagner_pressure": (
        [(COEF, 640.0, 3200000.0, 400.0), (COEF, 640.0, 3200000.0, 640.0)],
        "763d980908c9ed40:40486e47 00000000006a4841:0050434a",
    ),
    "wagner36_pressure": (
        [(COEF, 640.0, 3200000.0, 400.0), (COEF, 640.0, 3200000.0, 640.0)],
        "da8f2b36bef1f040:f28d8747 00000000006a4841:0050434a",
    ),
    "lee_kesler_pressure": (
        [(640.0, 3200000.0, 0.2, 400.0), (640.0, 3200000.0, 0.2, 640.0)],
        "9793ac88eb53ef40:5c9f7a47 a4b8b099216a4841:0d51434a",
    ),
    "ambrose_walton_pressure": (
        [(640.0, 3200000.0, 0.2, 400.0), (640.0, 3200000.0, 0.2, 640.0)],
        "a119383c29c6ef40:4a317e47 00000000006a4841:0050434a",
    ),
    "acentric_factor": (
        [(3200000.0, 100000.0), (4000000.0, 200000.0)],
        "feb08e49302ae03f:8251013f 007a9f501344d33f:9b209a3e",
    ),
    "lee_kesler_acentric": (
        [(640.0, 3200000.0, 350.0), (700.0, 4000000.0, 400.0)],
        "a8cda6e845d9c7bf:2fca3ebe 0d2db6814aacb2bf:546295bd",
    ),
    "watson_enthalpy": (
        [(640.0, 350.0, 30000.0, 0.38, 400.0), (640.0, 350.0, 30000.0, 0.38, 640.0)],
        "4ae5ff9e9843db40:c51cda46 0000000000000000:00000000",
    ),
    "pitzer_enthalpy": (
        [(640.0, 0.2, 400.0), (640.0, 0.2, 640.0)],
        "b6d1e1293ca3e040:e1190547 0000000000000000:00000000",
    ),
    "riedel_enthalpy": (
        [(640.0, 3200000.0, 350.0), (700.0, 4000000.0, 400.0)],
        "72fac3c5a4e2d340:26159f46 e809c6bacd7dda40:6eeed346",
    ),
    "chen_enthalpy": (
        [(640.0, 3200000.0, 350.0), (700.0, 4000000.0, 400.0)],
        "b2e03ffcdb97d340:e0be9c46 bf65fb8f4364da40:1c22d346",
    ),
}


def _ok(condition: object) -> None:
    if not condition:
        raise AssertionError


@pytest.mark.parametrize(("name", "inputs", "bits"), [(n, *v) for n, v in BITS.items()])
def test_core_bits(name: str, inputs: list, bits: str) -> None:
    """Given two valid inputs, when either precision runs, then Rust bits match."""
    for args, expected in zip(inputs, bits.split(), strict=True):
        for suffix, fmt, want in zip(("", "_f32"), ("<d", "<f"), expected.split(":"), strict=True):
            fn = getattr(pkg, name + suffix)
            _ok(name + suffix in pkg.__all__)
            _ok(struct.pack(fmt, fn(*args)).hex() == want)


# Numeric record bytes and evaluation bits from the same direct C-library run.
LOADER = [
    (
        "invented;;;pressure;antoine;200;600;8 1500 -20",
        (
            "0100000000000000030000000000000000000000000069400000000000c08240"
            "0000000000002040000000000070974000000000000034c00000000000000000"
            "0000000000000000000000000000000000000000000000000000000000000000"
        ),
        "08d778575a767b40:d3b2db43",
    ),
    (
        "invented;;;capacity;dippr100;200;800;0.1 0.02 0.003 0.0004 0.00005",
        (
            "0100000003000000050000000000000000000000000069400000000000008940"
            "9a9999999999b93f7b14ae47e17a943ffa7e6abc7493683f2d431cebe2363a3f"
            "2d431cebe2360a3f000000000000000000000000000000000000000000000000"
        ),
        "6666666630651941:8329cb48",
    ),
]


@pytest.mark.parametrize(("line", "snapshot", "bits"), LOADER)
def test_loader_bits(line: str, snapshot: str, bits: str) -> None:
    """Given two lines, when parsed and evaluated, then both precisions match Rust bits."""
    for suffix, fmt, want in zip(("", "_f32"), ("<d", "<f"), bits.split(":"), strict=True):
        record = getattr(pkg, "parse_record" + suffix)(line=line)
        _ok(bytes(record).hex() == snapshot)
        value = getattr(pkg, "record_eval" + suffix)(record=record, t=300.0)
        _ok(struct.pack(fmt, value).hex() == want)


POSITIVE = "must be finite and greater than 0"
ERRORS = [
    ("lydersen_tc", (0.0, 0.25), (257, "tb", POSITIVE, 0)),
    ("nasa7_cp_r", (A7, 0.0), (513, "t", POSITIVE, 1)),
    ("eucken_conductivity", (44.0, 0.0, 0.00001), (513, "cv", POSITIVE, 1)),
    ("antoine_temperature", (8.0, 1500.0, -20.0, 0.0), (1025, "p", POSITIVE, 3)),
    ("parse_record", ("bad",), (1, "fields", "must have exactly eight fields", None)),
    (
        "lee_kesler_pressure",
        (640.0, 3200000.0, 0.2, 700.0),
        (1025, "t", "must not exceed the critical temperature", 3),
    ),
    (
        "watson_enthalpy",
        (640.0, 640.0, 30000.0, 0.38, 400.0),
        (513, "t_ref", "t_ref must be less than tc", 1),
    ),
]


@pytest.mark.parametrize(("name", "args", "want"), ERRORS)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_error_details(name: str, args: tuple, want: tuple, suffix: str) -> None:
    """Given an invalid input per module, when called, then the exact C detail is raised."""
    with pytest.raises(pkg.InvalidInputError) as info:
        getattr(pkg, name + suffix)(*args)
    err = info.value
    _ok((err.status, err.name, err.reason, err.position) == want)
    _ok((err.kind, err.kind_name) == (1, "invalid_input"))
    fields = ("expected", "found", "index", "expected_value", "found_value")
    _ok(all(getattr(err, n) is None for n in fields))


@pytest.mark.parametrize("suffix", ["", "_f32"])
@pytest.mark.parametrize("line", ["", "  # comment", "  "])
def test_absent_record(line: str, suffix: str) -> None:
    """Given a blank or comment, when parsed, then no record can be evaluated."""
    record = getattr(pkg, "parse_record" + suffix)(line)
    _ok(record.present == 0)
    with pytest.raises(pkg.InvalidInputError) as info:
        getattr(pkg, "record_eval" + suffix)(record, 300.0)
    err = info.value
    want = (257, "record", "must hold a parsed record", 0)
    _ok((err.status, err.name, err.reason, err.position) == want)


@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_record_type(suffix: str) -> None:
    """Given an arbitrary object, when evaluated, then it cannot reach the C pointer API."""
    with pytest.raises(TypeError, match="needs a Record"):
        getattr(pkg, "record_eval" + suffix)(object(), 300.0)


@pytest.mark.parametrize(
    ("kind", "expected"),
    [
        (1, pkg.InvalidInputError),
        (2, pkg.NoValueError),
        (3, pkg.NullPointerError),
        (4, pkg.PanicError),
        (5, pkg.UnknownError),
        (99, pkg.UnknownError),
    ],
)
@pytest.mark.parametrize("position_byte", [0, 1, 7, 255])
def test_status_exception_classes(
    kind: int,
    expected: type[pkg.ChemPropsError],
    position_byte: int,
) -> None:
    """Given encoded statuses, when checked, then class, detail and position survive."""
    status = kind | (position_byte << 8)
    detail = Detail()
    detail.code = status
    detail.field = b"input"
    detail.reason = b"invented failure"
    with pytest.raises(expected) as info:
        check(status, detail)
    err = info.value
    _ok(type(err) is expected)
    _ok(err.status == status)
    _ok(err.kind == kind)
    _ok(err.position == (position_byte - 1 if position_byte else None))
    _ok((err.name, err.reason) == ("input", "invented failure"))
    _ok(
        err.kind_name
        == {
            1: "invalid_input",
            2: "no_value",
            3: "null_pointer",
            4: "panic",
            5: "unknown_error",
        }.get(kind, "unknown"),
    )


def test_success_status_returns() -> None:
    """Given success, when checked, then no exception is raised."""
    _ok(check(0, Detail()) is None)
