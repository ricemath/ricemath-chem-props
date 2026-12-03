# Copyright (c) 2026 Kevin J. Rice
"""Locate and load the C library; ctypes mirrors of its structs; table of its prototypes."""

from __future__ import annotations

import ctypes
import os
import sys
from pathlib import Path

ENV_NAME = "RICEMATH_CHEM_PROPS_LIB"
_SUFFIXES = {"darwin": "dylib", "win32": "dll"}


class LibraryNotFoundError(OSError):
    """The C library is in neither of the two places that `load` searches."""


class Detail(ctypes.Structure):
    """Mirror of `RmChempropsErrorDetail`."""

    _fields_ = (
        ("code", ctypes.c_int32),
        ("set", ctypes.c_uint32),
        ("expected", ctypes.c_uint64),
        ("found", ctypes.c_uint64),
        ("index", ctypes.c_uint64),
        ("expected_value", ctypes.c_double),
        ("found_value", ctypes.c_double),
        ("field", ctypes.c_char * 32),
        ("reason", ctypes.c_char * 128),
    )


# Argument kinds: "real" (double or float), "aN" (pointer to N reals), "slice" (pointer and
# length), "text" (UTF-8 pointer and length). The output is "real" or "int".
PROTOTYPES: dict[str, tuple[tuple[str, ...], str]] = {
    "is_inchikey": (("text",), "int"),
    **{f"cg_{n}": (("real",), "real") for n in ("tc", "pc", "vc", "tb", "tm", "omega")},
    "rackett_volume": (("real",) * 4, "real"),
    "rackett_volume_ref": (("real",) * 5, "real"),
    "costald_volume": (("real",) * 4, "real"),
    "dippr_100": (("a5", "real"), "real"),
    "dippr_101": (("a5", "real"), "real"),
    "dippr_102": (("a4", "real"), "real"),
    "dippr_104": (("a5", "real"), "real"),
    "dippr_105": (("a4", "real"), "real"),
    "dippr_106": (("a5", "real", "real"), "real"),
    "dippr_107": (("a5", "real"), "real"),
    "group_sum": (("slice", "slice"), "real"),
    **{f"joback_{n}": (("real",), "real") for n in ("tb", "tm", "vc", "hf", "gf", "hvap", "hfus")},
    "joback_tc": (("real", "real"), "real"),
    "joback_pc": (("real", "real"), "real"),
    "joback_cp": (("a4", "real"), "real"),
    "joback_viscosity": (("real", "a2", "real"), "real"),
}


def _candidates() -> tuple[Path | None, Path]:
    env = os.environ.get(ENV_NAME)
    suffix = _SUFFIXES.get(sys.platform, "so")
    name = f"libricemath_chem_props_capi.{suffix}"
    root = Path(__file__).resolve().parents[2]
    return (Path(env) if env else None), root / "target" / "release" / name


def load() -> ctypes.CDLL:
    """Load the C library from the environment path, else from `target/release`."""
    env_path, default = _candidates()
    path = env_path if env_path is not None else default
    if not path.is_file():
        msg = f"C library not found: {ENV_NAME}={env_path}, default path {default}"
        raise LibraryNotFoundError(msg)
    return ctypes.CDLL(str(path))


LIB = load()
LIB.rm_chemprops_error_kind.argtypes = (ctypes.c_int32,)
LIB.rm_chemprops_error_kind.restype = ctypes.c_int32
LIB.rm_chemprops_error_kind_name.argtypes = (ctypes.c_int32,)
LIB.rm_chemprops_error_kind_name.restype = ctypes.c_char_p
LIB.rm_chemprops_version.argtypes = ()
LIB.rm_chemprops_version.restype = ctypes.c_char_p
