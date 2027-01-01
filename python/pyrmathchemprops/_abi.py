# Copyright (c) 2026 Kevin J. Rice
"""Shared C error-detail layout, without loading a native library."""

import ctypes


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
