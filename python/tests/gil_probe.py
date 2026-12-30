# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, in a fresh process."""

from __future__ import annotations

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return whether the global interpreter lock is on (always on before Python 3.13)."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def main() -> None:
    """Read the state before and after the import and print it as JSON."""
    before = gil_enabled()
    importlib.import_module("pyrmathchemprops")

    print(json.dumps({"before": before, "after": gil_enabled()}))


if __name__ == "__main__":
    main()
