# pyrmathchemprops

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-chem-props/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-chem-props/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-chem-props/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-chem-props/blob/main/vb/README.md)

This library works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
A process engineer needs these numbers to size a pump, a boiler or a distillation column.
A student needs them to check a hand calculation.
The library does not hold a table of chemicals. You bring your own numbers for the chemical, and the library does the maths.
For example, you know the three Antoine numbers of a liquid and its temperature. You call `antoine_pressure`, and it tells you the pressure of the vapor above the liquid at that temperature.
The library has the same functions in many languages, and the answers are the same.

`pyrmathchemprops` is the Python package of this library.
It is for a person who writes Python. You do not need to know Rust.
The package has the same functions as the other languages and gives the same answers.

## Install

```sh
pip install pyrmathchemprops
```

- The package is on PyPI. Release 0.1.1 came out on 2026-12-11.
- It needs Python 3.11 or later.
- Wheels (ready-made packages) exist for Linux x86_64 and aarch64, macOS x86_64 and arm64, and Windows x64.
- A wheel has no runtime dependency.

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 or later) | Wheels | On PyPI |
| Any other platform that has Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | Build it from the source (see the install steps) |
| Free-threaded Python 3.14t | Wheels for the free-threaded build | Built by the workflow; install from the source |

Use this line to import the package:

```python
import pyrmathchemprops as chem
```

More help: the [install guide](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/python-notes.md).
Technical details of the package are in the [Python guide](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/python.md).

## Quick start

This program calculates an Antoine vapor pressure and then the temperature for that pressure.
The coefficients are invented test numbers and describe no fluid.
The pressure and temperature units are the units of the coefficients.

```python
import pyrmathchemprops as chem

pressure = chem.antoine_pressure(4.5, 1500.0, -60.0, 400.0)
temperature = chem.antoine_temperature(4.5, 1500.0, -60.0, pressure)
print(f"pressure = {pressure:.6g}")
print(f"temperature = {temperature:.6g}")
```

```text
pressure = 1.22528
temperature = 400
```

This program gives an invalid input. The package raises an exception, and the program prints its cause.

```python
import pyrmathchemprops as chem

try:
    chem.rackett_volume(600.0, 4000000.0, 0.27, -1.0)
except chem.InvalidInputError as error:
    print(f"{error.name}: {error.reason}")
```

```text
t: must be finite and greater than 0
```

## Measured inputs

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows this call in each language.

A function also takes a measured number in place of a plain number. A measured number is an
object that has the attributes `nominal` and `std_dev`; the caller supplies its class. The function
name and the argument order do not change. A measured call returns a measured result, and a plain
call is the same as before: plain calls do not change, and the package does not import any
measured-number package.

```python
import pyrmathchemprops as chem


class Measured:
    """A measured number: a nominal value and a first-order offset from it."""

    def __init__(self, nominal, std_dev, offset=0.0):
        self.nominal, self.std_dev, self.offset = nominal, std_dev, offset

    def __sub__(self, other):
        return Measured(self.nominal, self.std_dev, self.offset + self.nominal - other)

    def __rmul__(self, factor):
        return Measured(0.0, 0.0, factor * self.offset)

    def __radd__(self, other):
        return Measured(0.0, 0.0, self.offset + getattr(other, "offset", other))


plain = chem.lorentz_sigma(3.0, 5.0)  # plain call, plain float
measured = chem.lorentz_sigma(Measured(3.0, 0.1, 1.0), 5.0)  # same name, same argument order
print(plain)
print(measured.offset - plain)
```

```text
4.0
0.5
```

The nominal value of the measured result has the same bits as the plain result for the same
nominal input. The `std_dev` follows the first derivative of the function. If you use one measured
number in two calls, keep it as one object: the covariance of the object is used, so the
difference of the two results has the combined `std_dev`, not that of two independent values.
If an interval of two standard deviations leaves the range of a function, the call gives its
result and a `NearLimitWarning` that names the input. A point where the plain call fails raises the
same `InvalidInputError` class with the input name.

## Functions

Temperatures are in K and pressures are in Pa, unless your coefficients set the units.
You can pass `float` or `int` values for numbers. Each function returns a `float`, except `is_inchikey` (a `bool`) and `parse_record` (a `Record`).
Each function has an `_f32` form, for example `antoine_pressure_f32`. It rounds the inputs and the result to single precision.

Index of the functions:

- [`antoine_pressure`](#antoine_pressure): Tells you the vapor pressure of a liquid at a given temperature.
- [`antoine_temperature`](#antoine_temperature): Tells you at which temperature a liquid has a given vapor pressure.
- [`wagner_pressure`](#wagner_pressure): Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers.
- [`wagner36_pressure`](#wagner36_pressure): Tells you the vapor pressure from the critical point and four Wagner numbers of the second form.
- [`lee_kesler_pressure`](#lee_kesler_pressure): Gives a rough vapor pressure when you know only the critical point and the acentric factor.
- [`ambrose_walton_pressure`](#ambrose_walton_pressure): Gives a rough vapor pressure from the critical point and the acentric factor.
- [`acentric_factor`](#acentric_factor): Tells you the acentric factor of a chemical.
- [`lee_kesler_acentric`](#lee_kesler_acentric): Estimates the acentric factor when you know the critical point and the normal boiling point.
- [`rackett_volume`](#rackett_volume): Tells you the volume of one mole of a liquid at a given temperature.
- [`rackett_volume_ref`](#rackett_volume_ref): Tells you the volume of one mole of a liquid at a new temperature.
- [`costald_volume`](#costald_volume): Tells you the volume of one mole of a liquid at a given temperature.
- [`watson_enthalpy`](#watson_enthalpy): Tells you the heat that turns one mole of liquid into gas at a new temperature.
- [`pitzer_enthalpy`](#pitzer_enthalpy): Tells you the heat that turns one mole of liquid into gas at a given temperature.
- [`riedel_enthalpy`](#riedel_enthalpy): Tells you the heat that turns one mole of liquid into gas at the normal boiling point.
- [`chen_enthalpy`](#chen_enthalpy): Tells you the heat that turns one mole of liquid into gas at the normal boiling point.
- [`dippr_100`](#dippr_100): Works out a property at a temperature from a polynomial.
- [`dippr_101`](#dippr_101): Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.
- [`dippr_102`](#dippr_102): Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.
- [`dippr_104`](#dippr_104): Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.
- [`dippr_105`](#dippr_105): Works out the density of a liquid at a given temperature.
- [`dippr_106`](#dippr_106): Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.
- [`dippr_107`](#dippr_107): Works out the heat capacity of an ideal gas at a given temperature.
- [`nasa7_cp_r`](#nasa7_cp_r): Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant.
- [`nasa7_h_rt`](#nasa7_h_rt): Tells you the enthalpy of an ideal gas, as a ratio to `R t`.
- [`nasa7_s_r`](#nasa7_s_r): Tells you the entropy of an ideal gas, as a ratio to the gas constant.
- [`nasa9_cp_r`](#nasa9_cp_r): Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant.
- [`nasa9_h_rt`](#nasa9_h_rt): Tells you the enthalpy of an ideal gas, as a ratio to `R t`.
- [`nasa9_s_r`](#nasa9_s_r): Tells you the entropy of an ideal gas, as a ratio to the gas constant.
- [`shomate_cp`](#shomate_cp): Tells you how much heat one mole of an ideal gas needs to warm up by 1 K.
- [`shomate_enthalpy`](#shomate_enthalpy): Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.
- [`shomate_entropy`](#shomate_entropy): Tells you the entropy of one mole of an ideal gas at the temperature `t`.
- [`letsou_stiel_viscosity`](#letsou_stiel_viscosity): Estimates the viscosity of a liquid at a high temperature.
- [`chapman_enskog_viscosity`](#chapman_enskog_viscosity): Estimates the viscosity of a dilute gas at a given temperature.
- [`sato_riedel_conductivity`](#sato_riedel_conductivity): Estimates how well a liquid carries heat.
- [`eucken_conductivity`](#eucken_conductivity): Estimates how well a dilute gas carries heat.
- [`eucken_modified_conductivity`](#eucken_modified_conductivity): Estimates how well a dilute gas carries heat.
- [`group_sum`](#group_sum): Adds up the parts of a molecule.
- [`joback_tb`](#joback_tb): Estimates the normal boiling point of a chemical from the groups in its molecule.
- [`joback_tm`](#joback_tm): Estimates the melting point of a chemical from the groups in its molecule.
- [`joback_tc`](#joback_tc): Estimates the critical temperature of a chemical.
- [`joback_pc`](#joback_pc): Estimates the critical pressure of a chemical.
- [`joback_vc`](#joback_vc): Estimates the volume of one mole of a chemical at its critical point.
- [`joback_hf`](#joback_hf): Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- [`joback_gf`](#joback_gf): Estimates the Gibbs energy of formation of an ideal gas.
- [`joback_hvap`](#joback_hvap): Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- [`joback_hfus`](#joback_hfus): Estimates the heat that melts one mole of a solid at its melting point.
- [`joback_cp`](#joback_cp): Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.
- [`joback_viscosity`](#joback_viscosity): Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.
- [`lydersen_tc`](#lydersen_tc): Estimates the critical temperature of a chemical.
- [`lydersen_pc`](#lydersen_pc): Estimates the critical pressure of a chemical.
- [`lydersen_vc`](#lydersen_vc): Estimates the volume of one mole of a chemical at its critical point.
- [`cg_tc`](#cg_tc): Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- [`cg_pc`](#cg_pc): Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- [`cg_vc`](#cg_vc): Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- [`cg_tb`](#cg_tb): Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- [`cg_tm`](#cg_tm): Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- [`cg_omega`](#cg_omega): Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- [`parse_record`](#parse_record): Reads one line of text with the coefficients of one chemical and one property.
- [`record_eval`](#record_eval): Works out the property of a record at a temperature.
- [`is_inchikey`](#is_inchikey): Tells you if a text has the form of an InChIKey.

### `antoine_pressure`

- **In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.
- **Call:** `antoine_pressure(a: float, b: float, c: float, t: float) -> float`. The form `antoine_pressure_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | set by your numbers | The Antoine numbers | finite; their unit follows your source |
| `b` | `float` | set by your numbers | The Antoine numbers | finite; their unit follows your source |
| `c` | `float` | set by your numbers | The Antoine numbers | finite; their unit follows your source |
| `t` | `float` | the unit of your numbers | The temperature | finite, and `t + c` must be above 0 |

- **Result:** `float`. Unit: the pressure unit of your numbers. The vapor pressure, in the pressure unit of your numbers.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not a finite number, `t + c` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.antoine_pressure(4.5, 1500.0, -60.0, 400.0)
print(f"{result:.6g}")
```

```text
1.22528
```

- **Method:** The base-10 Antoine equation, `log10(p) = a - b / (t + c)`.

### `antoine_temperature`

- **In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.
- **Call:** `antoine_temperature(a: float, b: float, c: float, p: float) -> float`. The form `antoine_temperature_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `float` | set by your numbers | The Antoine numbers | finite |
| `b` | `float` | set by your numbers | The Antoine numbers | finite |
| `c` | `float` | set by your numbers | The Antoine numbers | finite |
| `p` | `float` | the unit of your numbers | The pressure | finite, above 0 |

- **Result:** `float`. Unit: the unit of your numbers. The temperature, in the unit of your numbers.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.antoine_temperature(4.5, 1500.0, -60.0, 1.0)
print(f"{result:.6g}")
```

```text
393.333
```

- **Method:** The Antoine equation solved for the temperature, `t = b / (a - log10(p)) - c`.

### `wagner_pressure`

- **In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.
- **Call:** `wagner_pressure(coef: Sequence[float], tc: float, pc: float, t: float) -> float`. The form `wagner_pressure_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coef` | `Sequence[float]` | none | Four Wagner numbers `[A, B, C, D]` | finite |
| `tc` | `float` | K | Critical temperature | finite, above 0 |
| `pc` | `float` | set by your numbers | Critical pressure | finite, above 0 |
| `t` | `float` | K | Temperature | finite, above 0, not above `tc` |

- **Result:** `float`. Unit: see the meaning. The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.wagner_pressure([-7.0, 1.5, -2.5, -3.0], 600.0, 4.0e6, 450.0)
print(f"{result:.6g}")
```

```text
447038
```

- **Method:** The Wagner equation with the powers 1, 1.5, 2.5 and 5 of the distance from the critical point.

### `wagner36_pressure`

- **In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.
- **Call:** `wagner36_pressure(coef: Sequence[float], tc: float, pc: float, t: float) -> float`. The form `wagner36_pressure_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `coef` | `Sequence[float]` | none | Four Wagner numbers `[A, B, C, D]` | finite |
| `tc` | `float` | K | Critical temperature | finite, above 0 |
| `pc` | `float` | set by your numbers | Critical pressure | finite, above 0 |
| `t` | `float` | K | Temperature | finite, above 0, not above `tc` |

- **Result:** `float`. Unit: see the meaning. The vapor pressure, in the unit of `pc`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.wagner36_pressure([-7.0, 1.5, -2.5, -3.0], 600.0, 4.0e6, 450.0)
print(f"{result:.6g}")
```

```text
472320
```

- **Method:** The Wagner equation with the powers 1, 1.5, 3 and 6 of the distance from the critical point.

### `lee_kesler_pressure`

- **In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.
- **Call:** `lee_kesler_pressure(tc: float, pc: float, omega: float, t: float) -> float`. The form `lee_kesler_pressure_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `pc` | `float` | Pa | Critical pressure | above 0 |
| `omega` | `float` | none | Acentric factor | finite |
| `t` | `float` | K | Temperature | above 0, not above `tc` |

- **Result:** `float`. Unit: Pa. The vapor pressure in Pa.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.lee_kesler_pressure(600.0, 4.0e6, 0.3, 450.0)
print(f"{result:.6g}")
```

```text
395407
```

- **Method:** The Lee-Kesler corresponding-states equation, with the reduced temperature and the acentric factor.

### `ambrose_walton_pressure`

- **In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.
- **Call:** `ambrose_walton_pressure(tc: float, pc: float, omega: float, t: float) -> float`. The form `ambrose_walton_pressure_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `pc` | `float` | Pa | Critical pressure | above 0 |
| `omega` | `float` | none | Acentric factor | finite |
| `t` | `float` | K | Temperature | above 0, not above `tc` |

- **Result:** `float`. Unit: Pa. The vapor pressure in Pa.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.ambrose_walton_pressure(600.0, 4.0e6, 0.3, 450.0)
print(f"{result:.6g}")
```

```text
393423
```

- **Method:** The Ambrose-Walton corresponding-states equation.

### `acentric_factor`

- **In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.
- **Call:** `acentric_factor(pc: float, psat: float) -> float`. The form `acentric_factor_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `pc` | `float` | set by your numbers | Critical pressure | above 0 |
| `psat` | `float` | the same unit as `pc` | Vapor pressure at `t = 0.7 tc` | above 0 |

- **Result:** `float`. Unit: none. The acentric factor. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `pc` or `psat` is not finite or is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.acentric_factor(4.0e6, 2.0e5)
print(f"{result:.6g}")
```

```text
0.30103
```

- **Method:** The definition, `omega = -log10(psat / pc) - 1`.

### `lee_kesler_acentric`

- **In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.
- **Call:** `lee_kesler_acentric(tc: float, pc: float, tb: float) -> float`. The form `lee_kesler_acentric_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `pc` | `float` | Pa | Critical pressure | above 0 |
| `tb` | `float` | K | Normal boiling point | above 0, below `tc` |

- **Result:** `float`. Unit: none. The acentric factor. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, one is 0 or less, `tb` is not below `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.lee_kesler_acentric(600.0, 4.0e6, 400.0)
print(f"{result:.6g}")
```

```text
0.358256
```

- **Method:** The Lee-Kesler equation solved for the acentric factor at the normal boiling point.

### `rackett_volume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.
- **Call:** `rackett_volume(tc: float, pc: float, zra: float, t: float) -> float`. The form `rackett_volume_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `pc` | `float` | Pa | Critical pressure | above 0 |
| `zra` | `float` | none | The Rackett factor | above 0 |
| `t` | `float` | K | Temperature | above 0, not above `tc` |

- **Result:** `float`. Unit: m³/mol. The molar volume in m³/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, one is 0 or less, `t` is above `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.rackett_volume(600.0, 4.0e6, 0.27, 400.0)
print(f"{result:.6g}")
```

```text
0.000129373
```

- **Method:** The Spencer-Danner form of the Rackett equation.

### `rackett_volume_ref`

- **In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.
- **Call:** `rackett_volume_ref(tc: float, zra: float, t_ref: float, v_ref: float, t: float) -> float`. The form `rackett_volume_ref_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `zra` | `float` | none | The Rackett factor | above 0 |
| `t_ref` | `float` | K | The known temperature | above 0, not above `tc` |
| `v_ref` | `float` | m³/mol | The volume at `t_ref` | above 0 |
| `t` | `float` | K | New temperature | above 0, not above `tc` |

- **Result:** `float`. Unit: m³/mol. The molar volume at `t` in m³/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.rackett_volume_ref(600.0, 0.27, 300.0, 1.0e-4, 400.0)
print(f"{result:.6g}")
```

```text
0.000112467
```

- **Method:** The Rackett equation, scaled by the known volume at the reference temperature.

### `costald_volume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.
- **Call:** `costald_volume(tc: float, v_star: float, omega: float, t: float) -> float`. The form `costald_volume_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `v_star` | `float` | m³/mol | The characteristic volume | above 0 |
| `omega` | `float` | none | Acentric factor | finite |
| `t` | `float` | K | Temperature | above 0; The ratio `t / tc` must be from 0.25 to 0.95 |

- **Result:** `float`. Unit: m³/mol. The molar volume in m³/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.costald_volume(600.0, 3.0e-4, 0.3, 400.0)
print(f"{result:.6g}")
```

```text
0.000113634
```

- **Method:** The COSTALD equation of Hankinson and Thomson.

### `watson_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.
- **Call:** `watson_enthalpy(tc: float, t_ref: float, h_ref: float, n: float, t: float) -> float`. The form `watson_enthalpy_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `t_ref` | `float` | K | The known temperature | above 0, below `tc` |
| `h_ref` | `float` | J/mol | The heat at `t_ref` | above 0 |
| `n` | `float` | none | The Watson exponent | above 0; 0.38 is common |
| `t` | `float` | K | New temperature | above 0, not above `tc` |

- **Result:** `float`. Unit: see the meaning. The enthalpy of vaporization at `t`, in the unit of `h_ref`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is below 0. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.watson_enthalpy(600.0, 300.0, 30000.0, 0.38, 400.0)
print(f"{result:.6g}")
```

```text
25716.2
```

- **Method:** The Watson scaling law, `h = h_ref ((tc - t) / (tc - t_ref))^n`.

### `pitzer_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.
- **Call:** `pitzer_enthalpy(tc: float, omega: float, t: float) -> float`. The form `pitzer_enthalpy_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `omega` | `float` | none | Acentric factor | finite |
| `t` | `float` | K | Temperature | above 0, not above `tc` |

- **Result:** `float`. Unit: J/mol. The enthalpy of vaporization in J/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is below 0. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.pitzer_enthalpy(600.0, 0.3, 400.0)
print(f"{result:.6g}")
```

```text
33869.7
```

- **Method:** The Pitzer corresponding-states equation.

### `riedel_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.
- **Call:** `riedel_enthalpy(tc: float, pc: float, tb: float) -> float`. The form `riedel_enthalpy_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `pc` | `float` | Pa | Critical pressure | above 0 |
| `tb` | `float` | K | Normal boiling point | above 0, below `tc` |

- **Result:** `float`. Unit: J/mol. The enthalpy of vaporization at `tb` in J/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, one is 0 or less, `tb` is not below `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is below 0. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.riedel_enthalpy(600.0, 4.0e6, 400.0)
print(f"{result:.6g}")
```

```text
36938.1
```

- **Method:** The Riedel equation.

### `chen_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.
- **Call:** `chen_enthalpy(tc: float, pc: float, tb: float) -> float`. The form `chen_enthalpy_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `pc` | `float` | Pa | Critical pressure | above 0 |
| `tb` | `float` | K | Normal boiling point | above 0, below `tc` |

- **Result:** `float`. Unit: J/mol. The enthalpy of vaporization at `tb` in J/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, one is 0 or less, `tb` is not below `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is below 0. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.chen_enthalpy(600.0, 4.0e6, 400.0)
print(f"{result:.6g}")
```

```text
36530.4
```

- **Method:** The Chen equation.

### `dippr_100`

- **In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.
- **Call:** `dippr_100(c: Sequence[float], t: float) -> float`. The form `dippr_100_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `Sequence[float]` | set by your numbers | Five coefficients `[A, B, C, D, E]` | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: see the meaning. The property, in the unit of your coefficients.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.dippr_100([1.0, 0.01, 1.0e-5, 0.0, 0.0], 300.0)
print(f"{result:.6g}")
```

```text
4.9
```

- **Method:** DIPPR form 100, `A + B t + C t² + D t³ + E t⁴`.

### `dippr_101`

- **In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.
- **Call:** `dippr_101(c: Sequence[float], t: float) -> float`. The form `dippr_101_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `Sequence[float]` | set by your numbers | Five coefficients `[A, B, C, D, E]` | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: see the meaning. The property, in the unit of your coefficients. It is always above 0.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is 0 or less or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.dippr_101([70.0, -6000.0, -7.0, 1.0e-5, 2.0], 300.0)
print(f"{result:.6g}")
```

```text
58309.6
```

- **Method:** DIPPR form 101, `exp(A + B / t + C ln t + D t^E)`.

### `dippr_102`

- **In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.
- **Call:** `dippr_102(c: Sequence[float], t: float) -> float`. The form `dippr_102_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `Sequence[float]` | set by your numbers | Four coefficients `[A, B, C, D]` | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: see the meaning. The property, in the unit of your coefficients.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.dippr_102([1.0e-6, 0.8, 100.0, 0.0], 300.0)
print(f"{result:.6g}")
```

```text
7.19049e-05
```

- **Method:** DIPPR form 102, `A t^B / (1 + C / t + D / t²)`.

### `dippr_104`

- **In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.
- **Call:** `dippr_104(c: Sequence[float], t: float) -> float`. The form `dippr_104_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `Sequence[float]` | set by your numbers | Five coefficients `[A, B, C, D, E]` | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: see the meaning. The property, in the unit of your coefficients.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.dippr_104([0.1, -50.0, 1.0e6, 0.0, 0.0], 300.0)
print(f"{result:.6g}")
```

```text
-0.0296296
```

- **Method:** DIPPR form 104, `A + B / t + C / t³ + D / t⁸ + E / t⁹`.

### `dippr_105`

- **In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.
- **Call:** `dippr_105(c: Sequence[float], t: float) -> float`. The form `dippr_105_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `Sequence[float]` | set by your numbers | Four coefficients `[A, B, C, D]` | finite; `B` and `C` above 0 |
| `t` | `float` | K | Temperature | above 0, not above `C` |

- **Result:** `float`. Unit: see the meaning. The property, in the unit of your coefficients.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.dippr_105([1.0, 0.3, 600.0, 0.28], 300.0)
print(f"{result:.6g}")
```

```text
8.98498
```

- **Method:** DIPPR form 105, `A / B^(1 + (1 - t / C)^D)`.

### `dippr_106`

- **In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.
- **Call:** `dippr_106(c: Sequence[float], tc: float, t: float) -> float`. The form `dippr_106_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `Sequence[float]` | set by your numbers | Five coefficients `[A, B, C, D, E]` | finite |
| `tc` | `float` | K | Critical temperature | finite, above 0 |
| `t` | `float` | K | Temperature | above 0, not above `tc` |

- **Result:** `float`. Unit: see the meaning. The property, in the unit of your coefficients.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.dippr_106([50000.0, 0.4, 0.0, 0.0, 0.0], 600.0, 300.0)
print(f"{result:.6g}")
```

```text
37892.9
```

- **Method:** DIPPR form 106, `A (1 - tr)^(B + C tr + D tr² + E tr³)` with `tr = t / tc`.

### `dippr_107`

- **In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.
- **Call:** `dippr_107(c: Sequence[float], t: float) -> float`. The form `dippr_107_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `Sequence[float]` | set by your numbers | Five coefficients `[A, B, C, D, E]` | finite; `C` and `E` above 0 |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: see the meaning. The property, in the unit of your coefficients.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.dippr_107([30000.0, 80000.0, 1500.0, 50000.0, 700.0], 300.0)
print(f"{result:.6g}")
```

```text
40412.8
```

- **Method:** DIPPR form 107, with a `sinh` term and a `cosh` term.

### `nasa7_cp_r`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.
- **Call:** `nasa7_cp_r(a: Sequence[float], t: float) -> float`. The form `nasa7_cp_r_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[float]` | set by your numbers | Seven coefficients | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: none. `cp / R`. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.nasa7_cp_r([3.5, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15, -1000.0, 3.0], 300.0)
print(f"{result:.6g}")
```

```text
3.79126
```

- **Method:** The NASA 7-term polynomial for heat capacity.

### `nasa7_h_rt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.
- **Call:** `nasa7_h_rt(a: Sequence[float], t: float) -> float`. The form `nasa7_h_rt_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[float]` | set by your numbers | Seven coefficients | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: none. `h / (R t)`. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.nasa7_h_rt([3.5, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15, -1000.0, 3.0], 300.0)
print(f"{result:.6g}")
```

```text
0.313733
```

- **Method:** The NASA 7-term polynomial for enthalpy.

### `nasa7_s_r`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.
- **Call:** `nasa7_s_r(a: Sequence[float], t: float) -> float`. The form `nasa7_s_r_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[float]` | set by your numbers | Seven coefficients | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: none. `s / R`. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.nasa7_s_r([3.5, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15, -1000.0, 3.0], 300.0)
print(f"{result:.6g}")
```

```text
23.2588
```

- **Method:** The NASA 7-term polynomial for entropy.

### `nasa9_cp_r`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `nasa9_cp_r(a: Sequence[float], t: float) -> float`. The form `nasa9_cp_r_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[float]` | set by your numbers | Nine coefficients | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: none. `cp / R`. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.nasa9_cp_r([0.0, 0.0, 3.5, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15, -1000.0, 3.0], 300.0)
print(f"{result:.6g}")
```

```text
3.79126
```

- **Method:** The NASA 9-term polynomial for heat capacity.

### `nasa9_h_rt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.
- **Call:** `nasa9_h_rt(a: Sequence[float], t: float) -> float`. The form `nasa9_h_rt_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[float]` | set by your numbers | Nine coefficients | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: none. `h / (R t)`. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.nasa9_h_rt([0.0, 0.0, 3.5, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15, -1000.0, 3.0], 300.0)
print(f"{result:.6g}")
```

```text
0.313733
```

- **Method:** The NASA 9-term polynomial for enthalpy.

### `nasa9_s_r`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `nasa9_s_r(a: Sequence[float], t: float) -> float`. The form `nasa9_s_r_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `Sequence[float]` | set by your numbers | Nine coefficients | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: none. `s / R`. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.nasa9_s_r([0.0, 0.0, 3.5, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15, -1000.0, 3.0], 300.0)
print(f"{result:.6g}")
```

```text
23.2588
```

- **Method:** The NASA 9-term polynomial for entropy.

### `shomate_cp`

- **In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.
- **Call:** `shomate_cp(c: Sequence[float], t: float) -> float`. The form `shomate_cp_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `Sequence[float]` | set by your numbers | Eight coefficients `[A, B, C, D, E, F, G, H]` | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: J/(mol K). The heat capacity in J/(mol K).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.shomate_cp([30.0, 5.0, 1.0, -0.5, 0.1, -10.0, 200.0, -5.0], 300.0)
print(f"{result:.6g}")
```

```text
32.6876
```

- **Method:** The Shomate equation for heat capacity, with `t / 1000` as the variable.

### `shomate_enthalpy`

- **In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.
- **Call:** `shomate_enthalpy(c: Sequence[float], t: float) -> float`. The form `shomate_enthalpy_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `Sequence[float]` | set by your numbers | Eight coefficients | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: see the meaning. The enthalpy change from 298.15 K, in kJ/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.shomate_enthalpy([30.0, 5.0, 1.0, -0.5, 0.1, -10.0, 200.0, -5.0], 300.0)
print(f"{result:.6g}")
```

```text
3.89965
```

- **Method:** The Shomate equation for enthalpy.

### `shomate_entropy`

- **In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.
- **Call:** `shomate_entropy(c: Sequence[float], t: float) -> float`. The form `shomate_entropy_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `c` | `Sequence[float]` | set by your numbers | Eight coefficients | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: J/(mol K). The entropy in J/(mol K).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a coefficient or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.shomate_entropy([30.0, 5.0, 1.0, -0.5, 0.1, -10.0, 200.0, -5.0], 300.0)
print(f"{result:.6g}")
```

```text
164.866
```

- **Method:** The Shomate equation for entropy.

### `letsou_stiel_viscosity`

- **In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.
- **Call:** `letsou_stiel_viscosity(tc: float, pc: float, omega: float, mw: float, t: float) -> float`. The form `letsou_stiel_viscosity_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `pc` | `float` | Pa | Critical pressure | above 0 |
| `omega` | `float` | none | Acentric factor | finite |
| `mw` | `float` | g/mol | Molar mass | above 0 |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: Pa. The viscosity in Pa s.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is 0 or less (the temperature is above the range of the method). Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.letsou_stiel_viscosity(600.0, 4.0e6, 0.3, 100.0, 350.0)
print(f"{result:.6g}")
```

```text
0.000322517
```

- **Method:** The Letsou-Stiel correlation with the reduced temperature.

### `chapman_enskog_viscosity`

- **In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.
- **Call:** `chapman_enskog_viscosity(mw: float, sigma: float, eps_k: float, t: float) -> float`. The form `chapman_enskog_viscosity_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mw` | `float` | g/mol | Molar mass | above 0 |
| `sigma` | `float` | angstrom | Molecule diameter | above 0 |
| `eps_k` | `float` | K | Energy ratio ε/k | above 0 |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: Pa. The viscosity in Pa s.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, an input is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.chapman_enskog_viscosity(28.0, 3.7, 90.0, 300.0)
print(f"{result:.6g}")
```

```text
1.76646e-05
```

- **Method:** The Chapman-Enskog equation with the collision integral of Neufeld.

### `sato_riedel_conductivity`

- **In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.
- **Call:** `sato_riedel_conductivity(tc: float, tb: float, mw: float, t: float) -> float`. The form `sato_riedel_conductivity_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tc` | `float` | K | Critical temperature | above 0 |
| `tb` | `float` | K | Normal boiling point | above 0, below `tc` |
| `mw` | `float` | g/mol | Molar mass | above 0 |
| `t` | `float` | K | Temperature | above 0, not above `tc` |

- **Result:** `float`. Unit: W/(m K). The thermal conductivity in W/(m K).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.sato_riedel_conductivity(600.0, 400.0, 100.0, 300.0)
print(f"{result:.6g}")
```

```text
0.137258
```

- **Method:** The Sato-Riedel correlation.

### `eucken_conductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
- **Call:** `eucken_conductivity(mw: float, cv: float, eta: float) -> float`. The form `eucken_conductivity_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mw` | `float` | g/mol | Molar mass | above 0 |
| `cv` | `float` | J/(mol K) | Heat capacity at constant volume | above 0 |
| `eta` | `float` | Pa | Viscosity s | above 0 |

- **Result:** `float`. Unit: W/(m K). The thermal conductivity in W/(m K).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, an input is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.eucken_conductivity(28.0, 20.8, 1.8e-5)
print(f"{result:.6g}")
```

```text
0.0253977
```

- **Method:** The Eucken relation, `k = eta (cv + 2.25 R) / M`.

### `eucken_modified_conductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.
- **Call:** `eucken_modified_conductivity(mw: float, cv: float, eta: float) -> float`. The form `eucken_modified_conductivity_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mw` | `float` | g/mol | Molar mass | above 0 |
| `cv` | `float` | J/(mol K) | Heat capacity at constant volume | above 0 |
| `eta` | `float` | Pa | Viscosity s | above 0 |

- **Result:** `float`. Unit: W/(m K). The thermal conductivity in W/(m K).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, an input is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.eucken_modified_conductivity(28.0, 20.8, 1.8e-5)
print(f"{result:.6g}")
```

```text
0.027111
```

- **Method:** The modified Eucken relation, `k = eta (1.32 cv + 1.77 R) / M`.

### `group_sum`

- **In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.
- **Call:** `group_sum(counts: Sequence[float], values: Sequence[float]) -> float`. The form `group_sum_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `counts` | `Sequence[float]` | none | How many groups of each kind | finite, not below 0; fractions are allowed |
| `values` | `Sequence[float]` | set by your numbers | The amount of each kind | finite; the same length as `counts` |

- **Result:** `float`. Unit: see the meaning. The sum of each count times its amount. An empty list gives 0.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.group_sum([2.0, 1.0, 0.5], [10.0, 20.0, 30.0])
print(f"{result:.6g}")
```

```text
55
```

- **Method:** The sum of `counts[k] * values[k]`, added in order.

### `joback_tb`

- **In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.
- **Call:** `joback_tb(sum: float) -> float`. The form `joback_tb_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The Joback group sum for boiling point | finite |

- **Result:** `float`. Unit: K. The normal boiling point in K.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is below 0 or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.joback_tb(100.0)
print(f"{result:.6g}")
```

```text
298
```

- **Method:** Joback: `198 + sum`.

### `joback_tm`

- **In plain words:** Estimates the melting point of a chemical from the groups in its molecule.
- **Call:** `joback_tm(sum: float) -> float`. The form `joback_tm_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The Joback group sum for melting point | finite |

- **Result:** `float`. Unit: K. The melting point in K.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is below 0 or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.joback_tm(100.0)
print(f"{result:.6g}")
```

```text
222.5
```

- **Method:** Joback: `122.5 + sum`.

### `joback_tc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.
- **Call:** `joback_tc(tb: float, sum: float) -> float`. The form `joback_tc_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tb` | `float` | K | Normal boiling point | above 0 |
| `sum` | `float` | set by your numbers | The Joback group sum for critical temperature | finite |

- **Result:** `float`. Unit: K. The critical temperature in K.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `tb` or `sum` is not finite, `tb` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is below 0 or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.joback_tc(400.0, 0.4)
print(f"{result:.6g}")
```

```text
493.827
```

- **Method:** Joback: `tb / (0.584 + 0.965 sum - sum²)`.

### `joback_pc`

- **In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.
- **Call:** `joback_pc(atoms: float, sum: float) -> float`. The form `joback_pc_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `atoms` | `float` | none | The number of atoms in the molecule | finite, above 0 |
| `sum` | `float` | set by your numbers | The Joback group sum for critical pressure | finite |

- **Result:** `float`. Unit: Pa. The critical pressure in Pa.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `atoms` or `sum` is not finite, `atoms` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.joback_pc(10.0, 0.1)
print(f"{result:.6g}")
```

```text
4.93827e+07
```

- **Method:** Joback: `1e5 / (0.113 + 0.0032 atoms - sum)²`.

### `joback_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `joback_vc(sum: float) -> float`. The form `joback_vc_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The Joback group sum for critical volume | finite |

- **Result:** `float`. Unit: m³/mol. The critical volume in m³/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is below 0 or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.joback_vc(50.0)
print(f"{result:.6g}")
```

```text
6.75e-05
```

- **Method:** Joback: `(17.5 + sum) * 1e-6`.

### `joback_hf`

- **In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- **Call:** `joback_hf(sum: float) -> float`. The form `joback_hf_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The Joback group sum for enthalpy of formation | finite |

- **Result:** `float`. Unit: J/mol. The enthalpy of formation in J/mol. It can be negative.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.joback_hf(-100.0)
print(f"{result:.6g}")
```

```text
-31710
```

- **Method:** Joback: `(68.29 + sum) * 1e3`.

### `joback_gf`

- **In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.
- **Call:** `joback_gf(sum: float) -> float`. The form `joback_gf_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The Joback group sum for Gibbs energy | finite |

- **Result:** `float`. Unit: J/mol. The Gibbs energy of formation in J/mol. It can be negative.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.joback_gf(-50.0)
print(f"{result:.6g}")
```

```text
3880
```

- **Method:** Joback: `(53.88 + sum) * 1e3`.

### `joback_hvap`

- **In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- **Call:** `joback_hvap(sum: float) -> float`. The form `joback_hvap_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The Joback group sum for enthalpy of vaporization | finite |

- **Result:** `float`. Unit: J/mol. The enthalpy of vaporization in J/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is below 0 or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.joback_hvap(30.0)
print(f"{result:.6g}")
```

```text
45300
```

- **Method:** Joback: `(15.30 + sum) * 1e3`.

### `joback_hfus`

- **In plain words:** Estimates the heat that melts one mole of a solid at its melting point.
- **Call:** `joback_hfus(sum: float) -> float`. The form `joback_hfus_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The Joback group sum for enthalpy of fusion | finite |

- **Result:** `float`. Unit: J/mol. The enthalpy of fusion in J/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.joback_hfus(10.0)
print(f"{result:.6g}")
```

```text
9120
```

- **Method:** Joback: `(-0.88 + sum) * 1e3`.

### `joback_cp`

- **In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.
- **Call:** `joback_cp(sums: Sequence[float], t: float) -> float`. The form `joback_cp_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sums` | `Sequence[float]` | set by your numbers | Four Joback group sums for the heat-capacity terms | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: J/(mol K). The heat capacity in J/(mol K).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a sum or `t` is not finite, `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.joback_cp([20.0, -0.2, 0.0004, -2.0e-7], 300.0)
print(f"{result:.6g}")
```

```text
-13.958
```

- **Method:** Joback: a polynomial of the third degree in the temperature.

### `joback_viscosity`

- **In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.
- **Call:** `joback_viscosity(mw: float, sums: Sequence[float], t: float) -> float`. The form `joback_viscosity_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mw` | `float` | g/mol | Molar mass | above 0 |
| `sums` | `Sequence[float]` | set by your numbers | Two Joback group sums for viscosity | finite |
| `t` | `float` | K | Temperature | above 0 |

- **Result:** `float`. Unit: Pa. The viscosity in Pa s.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, `mw` or `t` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is below 0 or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.joback_viscosity(100.0, [500.0, -3.0], 300.0)
print(f"{result:.6g}")
```

```text
4.90389e-05
```

- **Method:** Joback: `mw * exp((s0 - 597.82) / t + s1 - 11.202)`.

### `lydersen_tc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.
- **Call:** `lydersen_tc(tb: float, sum: float) -> float`. The form `lydersen_tc_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `tb` | `float` | K | Normal boiling point | above 0 |
| `sum` | `float` | set by your numbers | The Lydersen group sum | finite |

- **Result:** `float`. Unit: K. The critical temperature in K.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, `tb` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is 0 or less or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.lydersen_tc(400.0, 0.2)
print(f"{result:.6g}")
```

```text
550.206
```

- **Method:** Lydersen: `tb / (0.567 + sum - sum²)`.

### `lydersen_pc`

- **In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.
- **Call:** `lydersen_pc(mw: float, sum: float) -> float`. The form `lydersen_pc_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `mw` | `float` | g/mol | Molar mass | above 0 |
| `sum` | `float` | set by your numbers | The Lydersen group sum | finite |

- **Result:** `float`. Unit: Pa. The critical pressure in Pa.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): an input is not finite, `mw` is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is 0 or less or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.lydersen_pc(100.0, 0.3)
print(f"{result:.6g}")
```

```text
2.47375e+07
```

- **Method:** Lydersen: `101325 mw / (0.34 + sum)²`.

### `lydersen_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `lydersen_vc(sum: float) -> float`. The form `lydersen_vc_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The Lydersen group sum | finite |

- **Result:** `float`. Unit: m³/mol. The critical volume in m³/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is 0 or less or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.lydersen_vc(0.1)
print(f"{result:.6g}")
```

```text
4.01e-05
```

- **Method:** Lydersen: `(40 + sum) * 1e-6`.

### `cg_tc`

- **In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `cg_tc(sum: float) -> float`. The form `cg_tc_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The group sum | finite, above 0 |

- **Result:** `float`. Unit: K. The critical temperature in K.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite or is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is 0 or less or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.cg_tc(100.0)
print(f"{result:.6g}")
```

```text
834.125
```

- **Method:** Constantinou-Gani: `181.128 ln(sum)`.

### `cg_pc`

- **In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `cg_pc(sum: float) -> float`. The form `cg_pc_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The group sum | finite |

- **Result:** `float`. Unit: Pa. The critical pressure in Pa.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is 0 or less or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.cg_pc(10.0)
print(f"{result:.6g}")
```

```text
138030
```

- **Method:** Constantinou-Gani: `(1 / (sum + 0.10022)² + 1.3705) * 1e5`.

### `cg_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- **Call:** `cg_vc(sum: float) -> float`. The form `cg_vc_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The group sum | finite |

- **Result:** `float`. Unit: m³/mol. The critical volume in m³/mol.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is 0 or less or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.cg_vc(100.0)
print(f"{result:.6g}")
```

```text
0.0999957
```

- **Method:** Constantinou-Gani: `(sum - 0.00435) * 1e-3`.

### `cg_tb`

- **In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `cg_tb(sum: float) -> float`. The form `cg_tb_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The group sum | finite, above 0 |

- **Result:** `float`. Unit: K. The normal boiling point in K.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite or is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is 0 or less or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.cg_tb(100.0)
print(f"{result:.6g}")
```

```text
941.108
```

- **Method:** Constantinou-Gani: `204.359 ln(sum)`.

### `cg_tm`

- **In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `cg_tm(sum: float) -> float`. The form `cg_tm_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The group sum | finite, above 0 |

- **Result:** `float`. Unit: K. The melting point in K.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite or is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is 0 or less or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.cg_tm(100.0)
print(f"{result:.6g}")
```

```text
471.685
```

- **Method:** Constantinou-Gani: `102.425 ln(sum)`.

### `cg_omega`

- **In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `cg_omega(sum: float) -> float`. The form `cg_omega_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sum` | `float` | set by your numbers | The group sum | finite, above 0 |

- **Result:** `float`. Unit: none. The acentric factor. It has no unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `sum` is not finite or is 0 or less. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
  - `NoValueError` (also an `ArithmeticError`): the result is 0 or less or does not fit in the number type. Correct: use inputs that are inside the range of the method.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.cg_omega(5.0)
print(f"{result:.6g}")
```

```text
1.33217
```

- **Method:** Constantinou-Gani: `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`.

### `parse_record`

- **In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.
- **Call:** `parse_record(line: str) -> Record`. The form `parse_record_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `line` | `str` | none | Text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin` | see the meaning |

- **Result:** a `Record`, or a `Record` with `present == 0` for an empty line or a comment line. The fields are in the table after the example.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
- **Example:**

```python
import pyrmathchemprops as chem

line = "test liquid; ; ; psat; antoine; 250.0; 450.0; 4.5 1500.0 -60.0"
record = chem.parse_record(line)
print(record.present, record.count)
print(f"{record.tmin:.6g} {record.tmax:.6g}")
```

```text
1 3
250 450
```

- **Method:** The function splits the line, checks each field in order and keeps the coefficients in the record.

`Record` fields (read only):

| Field | Type | Meaning |
| --- | --- | --- |
| `present` | `int` | 1 when the record holds data; 0 for an empty line or a comment line. |
| `form` | `int` | Number code of the equation form. Do not set it by hand. |
| `count` | `int` | How many coefficients the form uses. |
| `tmin` | `float` | Lowest temperature of the record, in K. |
| `tmax` | `float` | Highest temperature of the record, in K. |
| `coefficients` | sequence of `float` | The coefficients. Only the first `count` are in use. |

### `record_eval`

- **In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.
- **Call:** `record_eval(record: Record, t: float) -> float`. The form `record_eval_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `record` | `Record` | none | A record from `parse_record` | see the meaning |
| `t` | `float` | K | Temperature | above 0, from `tmin` to `tmax` of the record |

- **Result:** `float`. Unit: the unit of the coefficients of the record. The property, in the unit of the coefficients of the record.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails. Cause: an input is outside its limits. Correct: read `error.name` and `error.reason`, then give an input inside the limits.
- **Example:**

```python
import pyrmathchemprops as chem

line = "test liquid; ; ; psat; antoine; 250.0; 450.0; 4.5 1500.0 -60.0"
record = chem.parse_record(line)
result = chem.record_eval(record, 400.0)
print(f"{result:.6g}")
```

```text
1.22528
```

- **Method:** The function calls the function of the form of the record (Antoine, Wagner, DIPPR, NASA 7 or Shomate).

### `is_inchikey`

- **In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.
- **Call:** `is_inchikey(key: str) -> bool`. The form `is_inchikey_f32` has the same arguments and rounds to single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `key` | `str` | none | The text to check | see the meaning |

- **Result:** `bool`. True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists.
- **Errors:**
  - It raises no `ChemPropsError`. It returns `False` for text of the wrong form.
  - `TypeError`: the argument is not a `str`. Pass a `str`.
- **Example:**

```python
import pyrmathchemprops as chem

result = chem.is_inchikey("AAAAAAAAAAAAAA-BBBBBBBBCC-D")
print(result)
```

```text
True
```

- **Method:** The function checks the length and the character classes of the three parts of the key.

### `wagner_temperature`

- **Call:** `wagner_temperature(coef, tc, pc, p, t_lo, t_hi)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K.
- **Result:** one number in K.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(
    f"{chem.wagner_temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0):.6f}"
)
```

```text
250.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `wagner_temperature_f32` takes the same inputs in single precision.

### `wagner36_temperature`

- **Call:** `wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K.
- **Result:** one number in K.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(
    f"{chem.wagner36_temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0):.6f}"
)
```

```text
250.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `wagner36_temperature_f32` takes the same inputs in single precision.

### `dippr_100_temperature`

- **Call:** `dippr_100_temperature(c, y, t_lo, t_hi)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K.
- **Result:** one number in K.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(f"{chem.dippr_100_temperature([2.0, 0.5, 0.0, 0.0, 0.0], 127.0, 200.0, 450.0):.6f}")
```

```text
250.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `dippr_100_temperature_f32` takes the same inputs in single precision.

### `dippr_101_temperature`

- **Call:** `dippr_101_temperature(c, y, t_lo, t_hi)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K.
- **Result:** one number in K.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(
    f"{chem.dippr_101_temperature([1.0, -100.0, 0.0, 0.0, 0.0], 1.8221188003905089, 200.0, 450.0):.6f}"
)
```

```text
250.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `dippr_101_temperature_f32` takes the same inputs in single precision.

### `dippr_102_temperature`

- **Call:** `dippr_102_temperature(c, y, t_lo, t_hi)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K.
- **Result:** one number in K.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(f"{chem.dippr_102_temperature([1.0, 1.0, 0.0, 0.0], 250.0, 200.0, 450.0):.6f}")
```

```text
250.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `dippr_102_temperature_f32` takes the same inputs in single precision.

### `dippr_104_temperature`

- **Call:** `dippr_104_temperature(c, y, t_lo, t_hi)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K.
- **Result:** one number in K.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(f"{chem.dippr_104_temperature([1.0, 100.0, 0.0, 0.0, 0.0], 1.4, 200.0, 450.0):.6f}")
```

```text
250.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `dippr_104_temperature_f32` takes the same inputs in single precision.

### `dippr_105_temperature`

- **Call:** `dippr_105_temperature(c, y, t_lo, t_hi)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K.
- **Result:** one number in K.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(
    f"{chem.dippr_105_temperature([1.0, 0.25, 600.0, 0.3], 13.008606632701007, 200.0, 450.0):.6f}"
)
```

```text
250.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `dippr_105_temperature_f32` takes the same inputs in single precision.

### `dippr_106_temperature`

- **Call:** `dippr_106_temperature(c, tc, y, t_lo, t_hi)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `c`: finite coefficients; `tc`: positive temperature in K; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K.
- **Result:** one number in K.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(
    f"{chem.dippr_106_temperature([0.5, 0.3, 0.0, 0.0, 0.0], 600.0, 0.4253486341099755, 200.0, 450.0):.6f}"
)
```

```text
250.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `dippr_106_temperature_f32` takes the same inputs in single precision.

### `dippr_107_temperature`

- **Call:** `dippr_107_temperature(c, y, t_lo, t_hi)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K.
- **Result:** one number in K.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(
    f"{chem.dippr_107_temperature([1.0, 100.0, 500.0, 0.0, 300.0], 31.408731935228438, 200.0, 450.0):.6f}"
)
```

```text
250.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `dippr_107_temperature_f32` takes the same inputs in single precision.

### `kay_tc`

- **Call:** `kay_tc(x, tc)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `x`: nonnegative fractions that sum to one; `tc`: finite caller values.
- **Result:** one number in K.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(f"{chem.kay_tc([0.25, 0.75], [400.0, 520.0]):.6f}")
```

```text
490.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `kay_tc_f32` takes the same inputs in single precision.

### `kay_pc`

- **Call:** `kay_pc(x, pc)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `x`: nonnegative fractions that sum to one; `pc`: finite caller values.
- **Result:** one number in the input pressure unit.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(f"{chem.kay_pc([0.25, 0.75], [4000000.0, 3100000.0]):.6f}")
```

```text
3325000.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `kay_pc_f32` takes the same inputs in single precision.

### `kay_omega`

- **Call:** `kay_omega(x, omega)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `x`: nonnegative fractions that sum to one; `omega`: finite caller values.
- **Result:** one number in dimensionless.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(f"{chem.kay_omega([0.25, 0.75], [0.1, 0.3]):.6f}")
```

```text
0.250000
```

- **Method:** Uses the core bracketed inverse or combining rule. `kay_omega_f32` takes the same inputs in single precision.

### `lorentz_sigma`

- **Call:** `lorentz_sigma(sigma_i, sigma_j)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `sigma_i`: finite caller values; `sigma_j`: finite caller values.
- **Result:** one number in the input length unit.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(f"{chem.lorentz_sigma(3.0, 4.0):.6f}")
```

```text
3.500000
```

- **Method:** Uses the core bracketed inverse or combining rule. `lorentz_sigma_f32` takes the same inputs in single precision.

### `berthelot_epsilon`

- **Call:** `berthelot_epsilon(eps_i, eps_j, k_ij)`
- **In plain words:** Finds a temperature from a property value or combines caller component values.
- **Inputs:** `eps_i`: finite caller values; `eps_j`: finite caller values; `k_ij`: finite caller values.
- **Result:** one number in the input energy or temperature unit.
- **Errors:** Invalid input raises `InvalidInputError`; an unbracketed or non-monotone inverse raises `NoValueError`.
- **Example:**

```python
import pyrmathchemprops as chem

print(f"{chem.berthelot_epsilon(100.0, 400.0, 0.0):.6f}")
```

```text
200.000000
```

- **Method:** Uses the core bracketed inverse or combining rule. `berthelot_epsilon_f32` takes the same inputs in single precision.

## Errors

A failed calculation raises a subclass of `ChemPropsError`:

- `InvalidInputError`: an input is invalid. It is also a `ValueError`.
- `NoValueError`: the calculation has no value. It is also an `ArithmeticError`.
- `NullPointerError`: a required pointer was null.
- `PanicError`: the library caught an internal panic.
- `UnknownError`: the failure has an unknown kind.

Each exception has these attributes:

- `status`, `kind`, `kind_name`: the status code, the kind number and the kind name.
- `name`: the name of the input that failed.
- `reason`: a short text that says what is wrong.
- `position`: the place of the input in a list, or `None`.
- `expected`, `found`, `index`, `expected_value`, `found_value`: more detail. Each one is `None` when it has no value.

```python
import pyrmathchemprops as chem

try:
    chem.antoine_pressure(4.5, 1500.0, -60.0, -100.0)
except chem.ChemPropsError as error:
    print(type(error).__name__, isinstance(error, ValueError))
    print(error.kind_name)
    print(error.name)
    print(error.reason)
    print(error.expected_value, error.found_value)
```

```text
InvalidInputError True
invalid_input
t
t + c must be greater than 0
None None
```

`LibraryNotFoundError` is an `OSError`. The package raises it at import when it cannot find its compiled library.
A wrong argument type can also raise `TypeError`, `ValueError` or `OverflowError`.
See the [Python guide](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/python.md) for how the package finds its library.

## Number types

The existing name chooses the number form from its real inputs, including list elements.
All Python `float` inputs keep the same double-precision answer as before.
All `numpy.float32` inputs choose single precision. The package never imports NumPy for you.
The existing `_f32` names also remain available and return a Python `float`.

Integers and `fractions.Fraction` inputs choose the ratio form. Most results are rounded once
per input and returned as a `float`. `lorentz_sigma` returns an exact `Fraction` when all its
inputs are integers or fractions. A Python float beside an integer or fraction chooses the
plain form. Each integer must fit a float exactly, including integers inside a list; for
example, `2**53 + 1` raises an error on a rounded path. `bool` is not a real input.
The C ratio boundary requires a signed 64-bit numerator and a positive signed 64-bit denominator.
A fraction with denominator zero raises `ZeroDivisionError` when it is made.
Single-precision calls reject inputs outside their finite range.

```python
from fractions import Fraction
import numpy as np
import pyrmathchemprops as chem

print(chem.lorentz_sigma(3.0, 4.0))
print(chem.lorentz_sigma(np.float32(3), np.float32(4)))
print(chem.lorentz_sigma(3, 4))
print(chem.lorentz_sigma(Fraction(3, 2), Fraction(5, 2)))
```

```text
3.5
3.5
7/2
2
```

Lists and tuples use caller-owned Python storage; the numerical library allocates no memory.
Their rounded ratio calls check integers and convert fractions before calling the plain function.
A `Record` retains its stored double-precision coefficients; `record_eval` selects the form
from its temperature. `parse_record` and `is_inchikey` have no numeric forms because their
input is text. The batch functions `dippr_100_batch`, `nasa7_cp_r_batch` and
`shomate_cp_batch` have no Python forms: this binding has no caller-owned output-buffer API.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/validation-report.json) holds the reference-row counts and worst errors for each numerical function with reference data, in double and single precision.
A 60-digit mpmath oracle gives the reference results.
Each entry reports `rows`, `error_rows` and the largest `abs(result - oracle) / (epsilon * scale)`.
These checks measure equation evaluation with invented inputs, not physical accuracy.
No check compares the results with an independent property library.
The method constants are not yet checked against the cited originals.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-chem-props/blob/main/CHANGELOG.md) has all releases.

- **Unreleased:** no change for a user after the last release.
- **Python 0.1.1 (2026-12-11):**
  - The package `pyrmathchemprops` is on PyPI.
  - It gives the same functions as the Rust crate. Errors are Python exceptions.
  - It has a documented example.
- **Rust 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07):** the Rust crate `ricemath-chem-props` is on crates.io. It computes every result of this package. It has 59 functions and holds no property data.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-chem-props/issues).

Not in this language: record_eval_propagate, record_eval_u, eucken_conductivity_propagate, eucken_conductivity_u, eucken_modified_conductivity_propagate, eucken_modified_conductivity_u, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature_propagate, antoine_temperature_u, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure_propagate, lee_kesler_pressure_u, chen_enthalpy_propagate, chen_enthalpy_u, pitzer_enthalpy_propagate, pitzer_enthalpy_u, riedel_enthalpy_propagate, riedel_enthalpy_u, watson_enthalpy_propagate, watson_enthalpy_u, joback_vc_u, joback_vc_propagate, joback_hf_u, joback_hf_propagate, joback_gf_u, joback_gf_propagate, joback_hvap_u, joback_hvap_propagate, joback_hfus_u, joback_hfus_propagate, lydersen_tc_u, lydersen_tc_propagate, lydersen_pc_u, lydersen_pc_propagate, lydersen_vc_u, lydersen_vc_propagate, lorentz_sigma_u, lorentz_sigma_propagate, berthelot_epsilon_u, berthelot_epsilon_propagate, letsou_stiel_viscosity_u, letsou_stiel_viscosity_propagate, chapman_enskog_viscosity_u, chapman_enskog_viscosity_propagate, sato_riedel_conductivity_u, sato_riedel_conductivity_propagate, cg_tc_u, cg_tc_propagate, cg_pc_u, cg_pc_propagate, cg_vc_u, cg_vc_propagate, cg_tb_u, cg_tb_propagate, cg_tm_u, cg_tm_propagate, cg_omega_u, cg_omega_propagate, rackett_volume_u, rackett_volume_propagate, rackett_volume_ref_u, rackett_volume_ref_propagate, costald_volume_u, costald_volume_propagate, joback_tb_u, joback_tb_propagate, joback_tm_u, joback_tm_propagate, joback_tc_u, joback_tc_propagate, joback_pc_u, joback_pc_propagate, batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch (the batch functions of the Rust crate)..

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

