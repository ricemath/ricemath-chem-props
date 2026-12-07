# Copyright (c) 2026 Kevin J. Rice
"""ctypes bindings over the ricemath-chem-props C library."""

from __future__ import annotations

from . import _functions
from ._errors import (
    ChemPropsError,
    InvalidInputError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ._functions import Record
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_chemprops_version().decode()
# The functions come from one table, so `__all__` is built with them at import time;
# `__init__.pyi` declares each name for type checkers.
globals().update(
    _functions.FUNCTIONS,
    __all__=[
        "ChemPropsError",
        "InvalidInputError",
        "LibraryNotFoundError",
        "NoValueError",
        "NullPointerError",
        "PanicError",
        "Record",
        "UnknownError",
        "__version__",
        *_functions.FUNCTIONS,
    ],
)
