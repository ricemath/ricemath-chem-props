# Copyright (c) 2026 Kevin J. Rice
"""Bindings over ricemath-chem-props: the pyo3 module when it is present, else ctypes."""

from __future__ import annotations

import importlib
import inspect

from ._missing import LibraryNotFoundError

# Loaded by name: the compiled module has no source file, so a static import reads as unresolved.
try:
    _backend = importlib.import_module(f"{__package__}._native_pyo3")
except ImportError:
    _backend = None

if _backend is not None:
    ChemPropsError = _backend.ChemPropsError
    InvalidInputError = _backend.InvalidInputError
    NoValueError = _backend.NoValueError
    NullPointerError = _backend.NullPointerError
    PanicError = _backend.PanicError
    Record = _backend.Record
    UnknownError = _backend.UnknownError
    __version__ = _backend.__version__

    # The pyo3 test hooks are not public names of the package.
    _HOOKS = frozenset({"raise_status", "raise_core_error"})
    _FUNCTIONS = {
        name: value
        for name, value in vars(_backend).items()
        if inspect.isbuiltin(value) and not name.startswith("_") and name not in _HOOKS
    }
else:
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
    from ._native import LIB
    from ._uncertain import NearLimitWarning

    __version__ = LIB.rm_chemprops_version().decode()
    _FUNCTIONS = _functions.FUNCTIONS

__all__ = [
    "ChemPropsError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NearLimitWarning",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Record",
    "UnknownError",
    "__version__",
]
from ._number_forms import _install

_install(_FUNCTIONS)

# The functions come from one table, so they join `__all__` at import time;
# `__init__.pyi` declares each name for type checkers.
globals().update(_FUNCTIONS, __all__=[*__all__, *_FUNCTIONS])
