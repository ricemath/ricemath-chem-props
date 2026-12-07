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
globals().update(_functions.FUNCTIONS)
__all__ = [
    "ChemPropsError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Record",
    "UnknownError",
    "__version__",
]
__all__ += [
    "cg_omega",
    "cg_omega_f32",
    "cg_pc",
    "cg_pc_f32",
    "cg_tb",
    "cg_tb_f32",
    "cg_tc",
    "cg_tc_f32",
    "cg_tm",
    "cg_tm_f32",
    "cg_vc",
    "cg_vc_f32",
    "costald_volume",
    "costald_volume_f32",
    "dippr_100",
    "dippr_100_f32",
    "dippr_101",
    "dippr_101_f32",
    "dippr_102",
    "dippr_102_f32",
    "dippr_104",
    "dippr_104_f32",
    "dippr_105",
    "dippr_105_f32",
    "dippr_106",
    "dippr_106_f32",
    "dippr_107",
    "dippr_107_f32",
    "group_sum",
    "group_sum_f32",
    "is_inchikey",
    "is_inchikey_f32",
    "joback_cp",
    "joback_cp_f32",
    "joback_gf",
    "joback_gf_f32",
    "joback_hf",
    "joback_hf_f32",
    "joback_hfus",
    "joback_hfus_f32",
    "joback_hvap",
    "joback_hvap_f32",
    "joback_pc",
    "joback_pc_f32",
    "joback_tb",
    "joback_tb_f32",
    "joback_tc",
    "joback_tc_f32",
    "joback_tm",
    "joback_tm_f32",
    "joback_vc",
    "joback_vc_f32",
    "joback_viscosity",
    "joback_viscosity_f32",
    "rackett_volume",
    "rackett_volume_f32",
    "rackett_volume_ref",
    "rackett_volume_ref_f32",
]

__all__ += [name for name in _functions.FUNCTIONS if name not in __all__]
