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
from ._native import LIB, LibraryNotFoundError

__version__ = LIB.rm_chemprops_version().decode()
globals().update(_functions.FUNCTIONS)
__all__ = [
    "ChemPropsError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "__version__",
]
__all__ += _functions.__all__
