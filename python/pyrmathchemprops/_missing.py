# Copyright (c) 2026 Kevin J. Rice
"""The error of a missing C library; this module loads nothing, so both backends export it."""

from __future__ import annotations


class LibraryNotFoundError(OSError):
    """The C library is in none of the places that `load` searches."""
