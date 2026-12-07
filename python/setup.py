#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Build the C library with cargo and place it in the platform wheel of pyrmchemprops."""

from __future__ import annotations

import os
import shutil
import sys
from pathlib import Path
from typing import TYPE_CHECKING

from setuptools import setup
from setuptools.command.build_py import build_py

if TYPE_CHECKING:
    from setuptools.command.bdist_wheel import bdist_wheel
else:
    try:
        from setuptools.command.bdist_wheel import bdist_wheel
    except ImportError:  # setuptools before 70.1 keeps bdist_wheel in the wheel package
        from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
CRATE = "ricemath-chem-props-capi"


def library_name() -> str:
    """Return the file name of the C library on this platform."""
    if sys.platform == "win32":
        return "ricemath_chem_props_capi.dll"
    if sys.platform == "darwin":
        return "libricemath_chem_props_capi.dylib"
    return "libricemath_chem_props_capi.so"


def release_dir() -> Path:
    """Return the cargo release folder, honouring `CARGO_BUILD_TARGET`."""
    target_dir = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
    triple = os.environ.get("CARGO_BUILD_TARGET")
    return target_dir / triple / "release" if triple else target_dir / "release"


class BuildPyWithLibrary(build_py):
    """Run `cargo build` for the C library and copy it into `pyrmchemprops/_lib/`."""

    def run(self) -> None:
        """Build the pure-Python files, then add the C library to the build copy."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            msg = "cargo is not on PATH; it is needed to build the C library"
            raise RuntimeError(msg)
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [cargo, "build", "--release", "--locked", "--manifest-path", manifest, "-p", CRATE],
        )
        source = release_dir() / library_name()
        if not source.is_file():
            msg = f"cargo did not produce {source}"
            raise FileNotFoundError(msg)
        destination = Path(self.build_lib) / "pyrmchemprops" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel `py3-none-<platform>`: ctypes needs no CPython ABI."""

    def finalize_options(self) -> None:
        """Mark the wheel as platform specific, so it is never `-any`."""
        super().finalize_options()
        self.root_is_pure = False

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag; replace the Python and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


# Build folders go under the cargo target folder, so a build leaves `python/` clean.
BUILD = ROOT / "target" / "python-build"
BUILD.mkdir(parents=True, exist_ok=True)
setup(
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": PlatformWheel},
    distclass=BinaryDistribution,
    options={"build": {"build_base": str(BUILD)}, "egg_info": {"egg_base": str(BUILD)}},
)
