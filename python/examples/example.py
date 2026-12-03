#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the C example results through the public Python package."""

import sys

import ricemath_chem_props as chem

# Invented inputs, not property data for any fluid.
sys.stdout.write(f"antoine_pressure = {chem.antoine_pressure(4.5, 1500.0, -60.0, 400.0):.15g}\n")
sys.stdout.write(f"dippr_100 = {chem.dippr_100([2.0, 0.5, 0.0, 0.0, 0.0], 300.0):.15g}\n")
sys.stdout.write(f"rackett_volume = {chem.rackett_volume(600.0, 4000000.0, 0.27, 300.0):.15g}\n")
sys.stdout.write(f"joback_tb_f32 = {chem.joback_tb_f32(100.0):.6g}\n")
sys.stdout.write(f"eucken_conductivity = {chem.eucken_conductivity(30.0, 20.0, 0.00001):.15g}\n")
try:
    chem.rackett_volume(600.0, 4000000.0, 0.27, -1.0)
except chem.InvalidInputError as error:
    sys.stdout.write(
        f"error code={error.status} kind={error.kind} name={error.kind_name} "
        f"position={error.position} field={error.name} reason={error.reason}\n",
    )
