# pyrmathchemprops

`pyrmathchemprops` calculates properties of pure chemical compounds in Python.
It gives vapor pressure, heat capacity, liquid molar volume and transport properties.
It is for engineers and scientists.
It uses the Antoine, Wagner, DIPPR, NASA, Shomate and group-contribution methods.
You supply all coefficients and group contributions; the package embeds no property data.

## Install

```sh
pip install pyrmathchemprops
```

The package supports Python 3.11 and later (`requires-python = ">=3.11"`).
Wheels are built for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows x64

A wheel has no runtime dependency.
Read the [install guide](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/python-notes.md).

## Example

This example calculates an Antoine vapor pressure and then the saturation temperature.
The coefficients are invented test numbers and describe no fluid.
The pressure and temperature units are the units of the coefficients.

```python
import pyrmathchemprops as chem

pressure = chem.antoine_pressure(4.5, 1500.0, -60.0, 400.0)
temperature = chem.antoine_temperature(4.5, 1500.0, -60.0, pressure)
print(f"pressure = {pressure:.6g}")
print(f"temperature = {temperature:.6g}")
try:
    chem.rackett_volume(600.0, 4000000.0, 0.27, -1.0)
except chem.InvalidInputError as error:
    print(f"{error.name}: {error.reason}")
```

The example prints this output:

```text
pressure = 1.22528
temperature = 400
t: must be finite and greater than 0
```

## What you can calculate

Temperatures are in K and pressures in Pa, unless the coefficients set the units.
Each numerical function also has an `_f32` form, for example `antoine_pressure_f32`.
See the [Python guide](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/python.md) for all arguments.

**Vapor pressure and acentric factor**

- `antoine_pressure`, `antoine_temperature`: Antoine equation and its inverse.
- `wagner_pressure`, `wagner36_pressure`: Wagner 2.5-5 and 3-6 forms.
- `lee_kesler_pressure`, `ambrose_walton_pressure`: corresponding-states estimates.
- `acentric_factor`, `lee_kesler_acentric`: acentric factor.

**DIPPR equation forms**

- `dippr_100`, `dippr_101`, `dippr_102`, `dippr_104`, `dippr_105`, `dippr_106`, `dippr_107`: forms with your coefficients.

**Ideal-gas heat capacity, enthalpy and entropy**

- `nasa7_cp_r`, `nasa7_h_rt`, `nasa7_s_r`: NASA 7-term, dimensionless ratios.
- `nasa9_cp_r`, `nasa9_h_rt`, `nasa9_s_r`: NASA 9-term, dimensionless ratios.
- `shomate_cp`, `shomate_enthalpy`, `shomate_entropy`: Shomate; J/(mol K), kJ/mol, J/(mol K).

**Saturated liquid molar volume (m³/mol)**

- `rackett_volume`, `rackett_volume_ref`: Rackett forms.
- `costald_volume`: COSTALD, for `0.25 <= t / tc <= 0.95`.

**Viscosity (Pa s) and thermal conductivity (W/(m K))**

- `letsou_stiel_viscosity`, `chapman_enskog_viscosity`: liquid and gas viscosity.
- `sato_riedel_conductivity`: liquid thermal conductivity.
- `eucken_conductivity`, `eucken_modified_conductivity`: gas thermal conductivity.

**Enthalpy of vaporization**

- `watson_enthalpy`, `pitzer_enthalpy`, `riedel_enthalpy`, `chen_enthalpy`.

**Group contributions**

- `group_sum`: weighted sum of your contributions.
- `joback_tb`, `joback_tm`, `joback_tc`, `joback_pc`, `joback_vc`: Joback temperatures, pressure and volume.
- `joback_hf`, `joback_gf`, `joback_hfus`, `joback_hvap`: Joback energies.
- `joback_cp`, `joback_viscosity`: Joback heat capacity and liquid viscosity.
- `lydersen_tc`, `lydersen_pc`, `lydersen_vc`: Lydersen critical properties.
- `cg_tb`, `cg_tm`, `cg_tc`, `cg_pc`, `cg_vc`, `cg_omega`: Constantinou-Gani estimates.

**Records and keys**

- `parse_record`, `record_eval`: read one text record and evaluate it at a temperature.
- `is_inchikey`: check the shape of an InChIKey, not its check digit.

## Errors and number types

A failed calculation raises a subclass of `ChemPropsError`:

- `InvalidInputError`: an input is invalid. It is also a `ValueError`.
- `NoValueError`: the calculation has no value. It is also an `ArithmeticError`.
- `NullPointerError`: a required pointer was null.
- `PanicError`: the library caught an internal panic.
- `UnknownError`: the failure has an unknown kind.

Each exception has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`.
`LibraryNotFoundError` is an `OSError`.
The package raises it at import when its fallback layer cannot find the C library.
A wrong argument can also raise `TypeError`, `ValueError` or `OverflowError`.

You can pass `float` or `int` values for real inputs.
Every numerical function returns a Python `float`.
The `_f32` form rounds the inputs and the result to single precision.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/validation-report.json) has 118 function and type entries for 59 functions.
It counts 2,228 fixture rows, and 1,102 of them expect an error.
A 60-digit mpmath oracle gives the reference results.
The largest `abs(result - oracle) / (epsilon * scale)` is 105.8 for double and 0.4694 for single precision.
These checks measure equation evaluation with invented inputs, not physical accuracy.
No check compares the results with an independent property library.
The method constants are not yet checked against the cited originals.

## Rust core

The package calls the Rust crate [`ricemath-chem-props`](https://crates.io/crates/ricemath-chem-props).
The Rust crate computes every numerical result.

## Licence

`MIT OR Apache-2.0`
