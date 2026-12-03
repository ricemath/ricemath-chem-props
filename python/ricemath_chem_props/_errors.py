# Copyright (c) 2026 Kevin J. Rice
"""Exceptions that carry the status code and the detail of a failed C call."""

from __future__ import annotations

import enum

from ._native import LIB, Detail

_POSITION_MIN = 256
_SET_FIELDS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)


class ErrorKind(enum.IntEnum):
    """Low byte of a status code."""

    OK = 0
    INVALID_INPUT = 1
    NO_VALUE = 2
    NULL_POINTER = 3
    PANIC = 4
    UNKNOWN_ERROR = 5


class ChemPropsError(Exception):
    """Base class: a C call returned a nonzero status."""

    def __init__(self, status: int, detail: Detail) -> None:
        """Copy the fields of `detail`; a number field not marked by `set` is None."""
        self.status = status
        self.kind = LIB.rm_chemprops_error_kind(status)
        self.kind_name = LIB.rm_chemprops_error_kind_name(status).decode()
        self.name = detail.field.decode("utf-8", "replace")
        self.reason = detail.reason.decode("utf-8", "replace")
        self.position = (status >> 8) - 1 if status >= _POSITION_MIN else None
        for bit, attr in _SET_FIELDS:
            setattr(self, attr, getattr(detail, attr) if detail.set & bit else None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ChemPropsError, ValueError):
    """Kind 1: the core rejected an input."""


class NoValueError(ChemPropsError, ArithmeticError):
    """Kind 2: the core has no value (a numeric failure)."""


class NullPointerError(ChemPropsError):
    """Kind 3: a required pointer was null."""


class PanicError(ChemPropsError):
    """Kind 4: an internal panic was caught."""


class UnknownError(ChemPropsError):
    """Kind 5, or a kind that this package does not know."""


_CLASSES = {
    ErrorKind.INVALID_INPUT: InvalidInputError,
    ErrorKind.NO_VALUE: NoValueError,
    ErrorKind.NULL_POINTER: NullPointerError,
    ErrorKind.PANIC: PanicError,
}


def check(code: int, detail: Detail) -> None:
    """Raise the exception class of the kind of `code`; return when `code` is 0."""
    if code == 0:
        return
    kind = code & 255
    raise _CLASSES.get(kind, UnknownError)(code, detail)
