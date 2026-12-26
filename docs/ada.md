# Ada chemprops

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#vb)

## What it does

This library works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it. You give it the numbers of a correlation. It gives back one number or an error. The Ada package has the same functions as the Rust crate. It holds no property data. All coefficients are inputs that you supply.

## Install

The crate is not in the Alire index yet. Make a copy of this repository, then add the crate from the copy. Use the crate name of `ada/alire.toml` and the path of the `ada` folder of your copy:

```sh
alr with ricemath_chem_props --use=<path of the copy>/ada
```

Or build from the copy with GNAT and `gprbuild`, with the project file in `ada/`:

```sh
gprbuild -P ada/ricemath_chem_props.gpr
```

Use Ada 2022. The tests need AUnit.

## Use

Each unit is a generic package with one formal type, `Real`. Use `Float` or `Long_Float`. Instantiate the unit that you need:

```ada
with Ricemath_Chem_Props.Vapor;

package Vapor is new Ricemath_Chem_Props.Vapor (Long_Float);
```

A function returns a `Result` record. When `R.Ok` is true, the number is `R.Item`. Else `R.Err` holds the error, and `Message (R.Err)` gives its text. The error kind is `Invalid_Input` (a bad input, with its name) or `No_Value` (the result is not a value). No function raises an exception for bad input.

## Example

The program is in `ada/examples/`. It uses three functions and one error case. The inputs are invented test numbers, not data of a real liquid.

```ada example-source
with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Chem_Props.Joback;
with Ricemath_Chem_Props.Vapor;
with Ricemath_Chem_Props.Vapor_Cs;

package body Chem_Example is

   use Ricemath_Chem_Props;

   package Vapor is new Ricemath_Chem_Props.Vapor (Long_Float);
   package Joback is new Ricemath_Chem_Props.Joback (Long_Float);
   package Vapor_Cs is new Ricemath_Chem_Props.Vapor_Cs (Long_Float);

   function Image (X : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 3, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Left);
   end Image;

   function Show (Label : String; R : Numeric_Result) return String is
   begin
      if R.Ok then
         return Label & " = " & Image (R.Item) & Ada.Characters.Latin_1.LF;
      else
         return
           Label & " failed: " & Message (R.Err) & Ada.Characters.Latin_1.LF;
      end if;
   end Show;

   function Report return String is
      Antoine : constant Numeric_Result :=
        Vapor.N.Pack (Vapor.Antoine_Pressure (8.0, 1_700.0, -40.0, 350.0));
      Tb      : constant Numeric_Result :=
        Joback.N.Pack (Joback.Joback_Tb (100.0));
      Lee     : constant Numeric_Result :=
        Vapor_Cs.N.Pack
          (Vapor_Cs.Lee_Kesler_Pressure (500.0, 3.0e6, 0.25, 400.0));
      Bad     : constant Numeric_Result :=
        Vapor.N.Pack (Vapor.Antoine_Pressure (8.0, 1_700.0, -40.0, 40.0));
   begin
      return
        Show ("antoine_pressure", Antoine)
        & Show ("joback_tb", Tb)
        & Show ("lee_kesler_pressure", Lee)
        & Show ("antoine_pressure (t + c = 0)", Bad);
   end Report;

end Chem_Example;
```

It prints:

```text example-output
antoine_pressure = 328.193
joback_tb = 298.000
lee_kesler_pressure = 564288.724
antoine_pressure (t + c = 0) failed: invalid input t: t + c must be greater than 0
```

Build and run it:

```sh
gprbuild -P ada/ricemath_chem_props.gpr -XRICEMATH_ADA_MODE=examples
```

## Functions

Not in this language: batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch.

<!-- Vapor pressure from your coefficients -->

### Antoine_Pressure

**In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.

**Call:** `Vapor.Antoine_Pressure (A, B, C, T)`. Generic package `Ricemath_Chem_Props.Vapor`, instantiated as `Vapor`. Parameters: `A, B, C, T`: `Real`.

**Inputs:** `a`, `b`, `c`: the Antoine numbers (finite; their unit follows your source). `t`: the temperature, in the unit of your numbers (finite, and `t + c` must be above 0).

**Units:** Vapor pressure (coefficient pressure units) (Antoine). A temperature is in K unless the inputs name your unit.

**Result:** The vapor pressure, in the pressure unit of your numbers.

**Errors:** The call does not raise an exception. An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The base-10 Antoine equation, `log10(p) = a - b / (t + c)`.

**Example:**

```ada
R : constant Vapor.Result := Vapor.Antoine_Pressure (A, B, C, T);
```

### Antoine_Temperature

**In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.

**Call:** `Vapor.Antoine_Temperature (A, B, C, P)`. Generic package `Ricemath_Chem_Props.Vapor`, instantiated as `Vapor`. Parameters: `A, B, C, P`: `Real`.

**Inputs:** `a`, `b`, `c`: the Antoine numbers (finite). `p`: the pressure, in the unit of your numbers (finite, above 0).

**Units:** Saturation temperature (coefficient temperature units) (Antoine). A temperature is in K unless the inputs name your unit.

**Result:** The temperature, in the unit of your numbers.

**Errors:** The call does not raise an exception. An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Antoine equation solved for the temperature, `t = b / (a - log10(p)) - c`.

**Example:**

```ada
R : constant Vapor.Result := Vapor.Antoine_Temperature (A, B, C, P);
```

### Wagner_Pressure

**In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.

**Call:** `Vapor.Wagner_Pressure (Coef, Tc, Pc, T)`. Generic package `Ricemath_Chem_Props.Vapor`, instantiated as `Vapor`. Parameters: `Coef`: `Coefficients_4`; `Tc, Pc, T`: `Real`.

**Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`).

**Units:** Vapor pressure (Pa) (Wagner 2.5-5). A temperature is in K unless the inputs name your unit.

**Result:** The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`.

**Errors:** The call does not raise an exception. An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Wagner equation with the powers 1, 1.5, 2.5 and 5 of the distance from the critical point.

**Example:**

```ada
R : constant Vapor.Result := Vapor.Wagner_Pressure (Coef, Tc, Pc, T);
```

### Wagner36_Pressure

**In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.

**Call:** `Vapor.Wagner36_Pressure (Coef, Tc, Pc, T)`. Generic package `Ricemath_Chem_Props.Vapor`, instantiated as `Vapor`. Parameters: `Coef`: `Coefficients_4`; `Tc, Pc, T`: `Real`.

**Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`).

**Units:** Vapor pressure (Pa) (Wagner 3-6). A temperature is in K unless the inputs name your unit.

**Result:** The vapor pressure, in the unit of `pc`.

**Errors:** The call does not raise an exception. An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Wagner equation with the powers 1, 1.5, 3 and 6 of the distance from the critical point.

**Example:**

```ada
R : constant Vapor.Result := Vapor.Wagner36_Pressure (Coef, Tc, Pc, T);
```

<!-- Vapor pressure and acentric factor from critical data -->

### Lee_Kesler_Pressure

**In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.

**Call:** `Vapor_Cs.Lee_Kesler_Pressure (Tc, Pc, Omega, T)`. Generic package `Ricemath_Chem_Props.Vapor_Cs`, instantiated as `Vapor_Cs`. Parameters: `Tc, Pc, Omega, T`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Units:** Vapor pressure (Pa) (Lee-Kesler). A temperature is in K unless the inputs name your unit.

**Result:** The vapor pressure in Pa.

**Errors:** The call does not raise an exception. An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Lee-Kesler corresponding-states equation, with the reduced temperature and the acentric factor.

**Example:**

```ada
R : constant Vapor_Cs.Result := Vapor_Cs.Lee_Kesler_Pressure (Tc, Pc, Omega, T);
```

### Ambrose_Walton_Pressure

**In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.

**Call:** `Vapor_Cs.Ambrose_Walton_Pressure (Tc, Pc, Omega, T)`. Generic package `Ricemath_Chem_Props.Vapor_Cs`, instantiated as `Vapor_Cs`. Parameters: `Tc, Pc, Omega, T`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Units:** Vapor pressure (Pa) (Ambrose-Walton). A temperature is in K unless the inputs name your unit.

**Result:** The vapor pressure in Pa.

**Errors:** The call does not raise an exception. An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Ambrose-Walton corresponding-states equation.

**Example:**

```ada
R : constant Vapor_Cs.Result := Vapor_Cs.Ambrose_Walton_Pressure (Tc, Pc, Omega, T);
```

### Acentric_Factor

**In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.

**Call:** `Vapor_Cs.Acentric_Factor (Pc, Psat)`. Generic package `Ricemath_Chem_Props.Vapor_Cs`, instantiated as `Vapor_Cs`. Parameters: `Pc, Psat`: `Real`.

**Inputs:** `pc`: critical pressure (above 0). `psat`: vapor pressure at `t = 0.7 tc`, in the same unit as `pc` (above 0).

**Units:** Acentric factor (unitless). A temperature is in K unless the inputs name your unit.

**Result:** The acentric factor. It has no unit.

**Errors:** The call does not raise an exception. `pc` or `psat` is not finite or is 0 or less. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The definition, `omega = -log10(psat / pc) - 1`.

**Example:**

```ada
R : constant Vapor_Cs.Result := Vapor_Cs.Acentric_Factor (Pc, Psat);
```

### Lee_Kesler_Acentric

**In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.

**Call:** `Vapor_Cs.Lee_Kesler_Acentric (Tc, Pc, Tb)`. Generic package `Ricemath_Chem_Props.Vapor_Cs`, instantiated as `Vapor_Cs`. Parameters: `Tc, Pc, Tb`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Units:** Acentric factor (unitless) (Lee-Kesler). A temperature is in K unless the inputs name your unit.

**Result:** The acentric factor. It has no unit.

**Errors:** The call does not raise an exception. An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Lee-Kesler equation solved for the acentric factor at the normal boiling point.

**Example:**

```ada
R : constant Vapor_Cs.Result := Vapor_Cs.Lee_Kesler_Acentric (Tc, Pc, Tb);
```

<!-- Enthalpy of vaporization -->

### Watson_Enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.

**Call:** `Vaporization.Watson_Enthalpy (Tc, T_Ref, H_Ref, Exponent, T)`. Generic package `Ricemath_Chem_Props.Vaporization`, instantiated as `Vaporization`. Parameters: `Tc, T_Ref, H_Ref, Exponent, T`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `t_ref`: the known temperature in K (above 0, below `tc`). `h_ref`: the heat at `t_ref` in J/mol (above 0). `n`: the Watson exponent (above 0; 0.38 is common). `t`: new temperature in K (above 0, not above `tc`).

**Units:** Enthalpy of vaporization (reference enthalpy units) (Watson). A temperature is in K unless the inputs name your unit.

**Result:** The enthalpy of vaporization at `t`, in the unit of `h_ref`.

**Errors:** The call does not raise an exception. An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Watson scaling law, `h = h_ref ((tc - t) / (tc - t_ref))^n`.

**Example:**

```ada
R : constant Vaporization.Result := Vaporization.Watson_Enthalpy (Tc, T_Ref, H_Ref, Exponent, T);
```

### Pitzer_Enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.

**Call:** `Vaporization.Pitzer_Enthalpy (Tc, Omega, T)`. Generic package `Ricemath_Chem_Props.Vaporization`, instantiated as `Vaporization`. Parameters: `Tc, Omega, T`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Units:** Enthalpy of vaporization (J/mol) (Pitzer). A temperature is in K unless the inputs name your unit.

**Result:** The enthalpy of vaporization in J/mol.

**Errors:** The call does not raise an exception. An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Pitzer corresponding-states equation.

**Example:**

```ada
R : constant Vaporization.Result := Vaporization.Pitzer_Enthalpy (Tc, Omega, T);
```

### Riedel_Enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.

**Call:** `Vaporization.Riedel_Enthalpy (Tc, Pc, Tb)`. Generic package `Ricemath_Chem_Props.Vaporization`, instantiated as `Vaporization`. Parameters: `Tc, Pc, Tb`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Units:** Enthalpy of vaporization (J/mol) (Riedel). A temperature is in K unless the inputs name your unit.

**Result:** The enthalpy of vaporization at `tb` in J/mol.

**Errors:** The call does not raise an exception. An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Riedel equation.

**Example:**

```ada
R : constant Vaporization.Result := Vaporization.Riedel_Enthalpy (Tc, Pc, Tb);
```

### Chen_Enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.

**Call:** `Vaporization.Chen_Enthalpy (Tc, Pc, Tb)`. Generic package `Ricemath_Chem_Props.Vaporization`, instantiated as `Vaporization`. Parameters: `Tc, Pc, Tb`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Units:** Enthalpy of vaporization (J/mol) (Chen). A temperature is in K unless the inputs name your unit.

**Result:** The enthalpy of vaporization at `tb` in J/mol.

**Errors:** The call does not raise an exception. An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Chen equation.

**Example:**

```ada
R : constant Vaporization.Result := Vaporization.Chen_Enthalpy (Tc, Pc, Tb);
```

<!-- DIPPR equations -->

### Dippr_100

**In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.

**Call:** `Dippr.Dippr_100 (C, T)`. Generic package `Ricemath_Chem_Props.Dippr`, instantiated as `Dippr`. Parameters: `C`: `Coefficients_5`; `T`: `Real`.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Units:** Property (coefficient units) (DIPPR 100). A temperature is in K unless the inputs name your unit.

**Result:** The property, in the unit of your coefficients.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** DIPPR form 100, `A + B t + C t² + D t³ + E t⁴`.

**Example:**

```ada
R : constant Dippr.Result := Dippr.Dippr_100 (C, T);
```

### Dippr_101

**In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.

**Call:** `Dippr.Dippr_101 (C, T)`. Generic package `Ricemath_Chem_Props.Dippr`, instantiated as `Dippr`. Parameters: `C`: `Coefficients_5`; `T`: `Real`.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Units:** Property (coefficient units) (DIPPR 101). A temperature is in K unless the inputs name your unit.

**Result:** The property, in the unit of your coefficients. It is always above 0.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** DIPPR form 101, `exp(A + B / t + C ln t + D t^E)`.

**Example:**

```ada
R : constant Dippr.Result := Dippr.Dippr_101 (C, T);
```

### Dippr_102

**In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.

**Call:** `Dippr.Dippr_102 (C, T)`. Generic package `Ricemath_Chem_Props.Dippr`, instantiated as `Dippr`. Parameters: `C`: `Coefficients_4`; `T`: `Real`.

**Inputs:** `c`: four coefficients `[A, B, C, D]` (finite). `t`: temperature in K (above 0).

**Units:** Property (coefficient units) (DIPPR 102). A temperature is in K unless the inputs name your unit.

**Result:** The property, in the unit of your coefficients.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** DIPPR form 102, `A t^B / (1 + C / t + D / t²)`.

**Example:**

```ada
R : constant Dippr.Result := Dippr.Dippr_102 (C, T);
```

### Dippr_104

**In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.

**Call:** `Dippr.Dippr_104 (C, T)`. Generic package `Ricemath_Chem_Props.Dippr`, instantiated as `Dippr`. Parameters: `C`: `Coefficients_5`; `T`: `Real`.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Units:** Property (coefficient units) (DIPPR 104). A temperature is in K unless the inputs name your unit.

**Result:** The property, in the unit of your coefficients.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** DIPPR form 104, `A + B / t + C / t³ + D / t⁸ + E / t⁹`.

**Example:**

```ada
R : constant Dippr.Result := Dippr.Dippr_104 (C, T);
```

### Dippr_105

**In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.

**Call:** `Dippr.Dippr_105 (C, T)`. Generic package `Ricemath_Chem_Props.Dippr`, instantiated as `Dippr`. Parameters: `C`: `Coefficients_4`; `T`: `Real`.

**Inputs:** `c`: four coefficients `[A, B, C, D]` (finite; `B` and `C` above 0). `t`: temperature in K (above 0, not above `C`).

**Units:** Density (coefficient units) (DIPPR 105). A temperature is in K unless the inputs name your unit.

**Result:** The property, in the unit of your coefficients.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** DIPPR form 105, `A / B^(1 + (1 - t / C)^D)`.

**Example:**

```ada
R : constant Dippr.Result := Dippr.Dippr_105 (C, T);
```

### Dippr_106

**In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.

**Call:** `Dippr.Dippr_106 (C, Tc, T)`. Generic package `Ricemath_Chem_Props.Dippr`, instantiated as `Dippr`. Parameters: `C`: `Coefficients_5`; `Tc, T`: `Real`.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `tc`: critical temperature in K (finite, above 0). `t`: temperature in K (above 0, not above `tc`).

**Units:** Property (coefficient units) (DIPPR 106). A temperature is in K unless the inputs name your unit.

**Result:** The property, in the unit of your coefficients.

**Errors:** The call does not raise an exception. A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** DIPPR form 106, `A (1 - tr)^(B + C tr + D tr² + E tr³)` with `tr = t / tc`.

**Example:**

```ada
R : constant Dippr.Result := Dippr.Dippr_106 (C, Tc, T);
```

### Dippr_107

**In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.

**Call:** `Dippr.Dippr_107 (C, T)`. Generic package `Ricemath_Chem_Props.Dippr`, instantiated as `Dippr`. Parameters: `C`: `Coefficients_5`; `T`: `Real`.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite; `C` and `E` above 0). `t`: temperature in K (above 0).

**Units:** Heat capacity (coefficient units) (DIPPR 107). A temperature is in K unless the inputs name your unit.

**Result:** The property, in the unit of your coefficients.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** DIPPR form 107, with a `sinh` term and a `cosh` term.

**Example:**

```ada
R : constant Dippr.Result := Dippr.Dippr_107 (C, T);
```

<!-- NASA and Shomate polynomials -->

### Nasa7_Cp_R

**In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.

**Call:** `Nasa.Nasa7_Cp_R (A, T)`. Generic package `Ricemath_Chem_Props.Nasa`, instantiated as `Nasa`. Parameters: `A`: `Coefficients_7`; `T`: `Real`.

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Units:** Heat capacity / R (unitless) (NASA 7-term). A temperature is in K unless the inputs name your unit.

**Result:** `cp / R`. It has no unit.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The NASA 7-term polynomial for heat capacity.

**Example:**

```ada
R : constant Nasa.Result := Nasa.Nasa7_Cp_R (A, T);
```

### Nasa7_H_Rt

**In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.

**Call:** `Nasa.Nasa7_H_Rt (A, T)`. Generic package `Ricemath_Chem_Props.Nasa`, instantiated as `Nasa`. Parameters: `A`: `Coefficients_7`; `T`: `Real`.

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Units:** Enthalpy / (R T) (unitless) (NASA 7-term). A temperature is in K unless the inputs name your unit.

**Result:** `h / (R t)`. It has no unit.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The NASA 7-term polynomial for enthalpy.

**Example:**

```ada
R : constant Nasa.Result := Nasa.Nasa7_H_Rt (A, T);
```

### Nasa7_S_R

**In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.

**Call:** `Nasa.Nasa7_S_R (A, T)`. Generic package `Ricemath_Chem_Props.Nasa`, instantiated as `Nasa`. Parameters: `A`: `Coefficients_7`; `T`: `Real`.

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Units:** Entropy / R (unitless) (NASA 7-term). A temperature is in K unless the inputs name your unit.

**Result:** `s / R`. It has no unit.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The NASA 7-term polynomial for entropy.

**Example:**

```ada
R : constant Nasa.Result := Nasa.Nasa7_S_R (A, T);
```

### Nasa9_Cp_R

**In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.

**Call:** `Nasa.Nasa9_Cp_R (A, T)`. Generic package `Ricemath_Chem_Props.Nasa`, instantiated as `Nasa`. Parameters: `A`: `Coefficients_9`; `T`: `Real`.

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Units:** Heat capacity / R (unitless) (NASA 9-term). A temperature is in K unless the inputs name your unit.

**Result:** `cp / R`. It has no unit.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The NASA 9-term polynomial for heat capacity.

**Example:**

```ada
R : constant Nasa.Result := Nasa.Nasa9_Cp_R (A, T);
```

### Nasa9_H_Rt

**In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.

**Call:** `Nasa.Nasa9_H_Rt (A, T)`. Generic package `Ricemath_Chem_Props.Nasa`, instantiated as `Nasa`. Parameters: `A`: `Coefficients_9`; `T`: `Real`.

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Units:** Enthalpy / (R T) (unitless) (NASA 9-term). A temperature is in K unless the inputs name your unit.

**Result:** `h / (R t)`. It has no unit.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The NASA 9-term polynomial for enthalpy.

**Example:**

```ada
R : constant Nasa.Result := Nasa.Nasa9_H_Rt (A, T);
```

### Nasa9_S_R

**In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.

**Call:** `Nasa.Nasa9_S_R (A, T)`. Generic package `Ricemath_Chem_Props.Nasa`, instantiated as `Nasa`. Parameters: `A`: `Coefficients_9`; `T`: `Real`.

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Units:** Entropy / R (unitless) (NASA 9-term). A temperature is in K unless the inputs name your unit.

**Result:** `s / R`. It has no unit.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The NASA 9-term polynomial for entropy.

**Example:**

```ada
R : constant Nasa.Result := Nasa.Nasa9_S_R (A, T);
```

### Shomate_Cp

**In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.

**Call:** `Nasa.Shomate_Cp (C, T)`. Generic package `Ricemath_Chem_Props.Nasa`, instantiated as `Nasa`. Parameters: `C`: `Coefficients_8`; `T`: `Real`.

**Inputs:** `c`: eight coefficients `[A, B, C, D, E, F, G, H]` (finite). `t`: temperature in K (above 0).

**Units:** Heat capacity (J/(mol K)) (Shomate). A temperature is in K unless the inputs name your unit.

**Result:** The heat capacity in J/(mol K).

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Shomate equation for heat capacity, with `t / 1000` as the variable.

**Example:**

```ada
R : constant Nasa.Result := Nasa.Shomate_Cp (C, T);
```

### Shomate_Enthalpy

**In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.

**Call:** `Nasa.Shomate_Enthalpy (C, T)`. Generic package `Ricemath_Chem_Props.Nasa`, instantiated as `Nasa`. Parameters: `C`: `Coefficients_8`; `T`: `Real`.

**Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0).

**Units:** H − H(298.15 K) (kJ/mol) (Shomate). A temperature is in K unless the inputs name your unit.

**Result:** The enthalpy change from 298.15 K, in kJ/mol.

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Shomate equation for enthalpy.

**Example:**

```ada
R : constant Nasa.Result := Nasa.Shomate_Enthalpy (C, T);
```

### Shomate_Entropy

**In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.

**Call:** `Nasa.Shomate_Entropy (C, T)`. Generic package `Ricemath_Chem_Props.Nasa`, instantiated as `Nasa`. Parameters: `C`: `Coefficients_8`; `T`: `Real`.

**Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0).

**Units:** Entropy (J/(mol K)) (Shomate). A temperature is in K unless the inputs name your unit.

**Result:** The entropy in J/(mol K).

**Errors:** The call does not raise an exception. A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Shomate equation for entropy.

**Example:**

```ada
R : constant Nasa.Result := Nasa.Shomate_Entropy (C, T);
```

<!-- Joback group methods -->

### Joback_Tb

**In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.

**Call:** `Joback.Joback_Tb (Sum)`. Generic package `Ricemath_Chem_Props.Joback`, instantiated as `Joback`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the Joback group sum for boiling point (finite).

**Units:** Normal boiling temperature (K) (Joback). A temperature is in K unless the inputs name your unit.

**Result:** The normal boiling point in K.

**Errors:** The call does not raise an exception. `sum` is not finite, or the result is below 0 or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Joback: `198 + sum`.

**Example:**

```ada
R : constant Joback.Result := Joback.Joback_Tb (Sum);
```

### Joback_Tm

**In plain words:** Estimates the melting point of a chemical from the groups in its molecule.

**Call:** `Joback.Joback_Tm (Sum)`. Generic package `Ricemath_Chem_Props.Joback`, instantiated as `Joback`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the Joback group sum for melting point (finite).

**Units:** Melting temperature (K) (Joback). A temperature is in K unless the inputs name your unit.

**Result:** The melting point in K.

**Errors:** The call does not raise an exception. `sum` is not finite, or the result is below 0 or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Joback: `122.5 + sum`.

**Example:**

```ada
R : constant Joback.Result := Joback.Joback_Tm (Sum);
```

### Joback_Tc

**In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.

**Call:** `Joback.Joback_Tc (Tb, Sum)`. Generic package `Ricemath_Chem_Props.Joback`, instantiated as `Joback`. Parameters: `Tb, Sum`: `Real`.

**Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Joback group sum for critical temperature (finite).

**Units:** Critical temperature (K) (Joback). A temperature is in K unless the inputs name your unit.

**Result:** The critical temperature in K.

**Errors:** The call does not raise an exception. `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Joback: `tb / (0.584 + 0.965 sum - sum²)`.

**Example:**

```ada
R : constant Joback.Result := Joback.Joback_Tc (Tb, Sum);
```

### Joback_Pc

**In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.

**Call:** `Joback.Joback_Pc (Atoms, Sum)`. Generic package `Ricemath_Chem_Props.Joback`, instantiated as `Joback`. Parameters: `Atoms, Sum`: `Real`.

**Inputs:** `atoms`: the number of atoms in the molecule (finite, above 0). `sum`: the Joback group sum for critical pressure (finite).

**Units:** Critical pressure (Pa) (Joback). A temperature is in K unless the inputs name your unit.

**Result:** The critical pressure in Pa.

**Errors:** The call does not raise an exception. `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Joback: `1e5 / (0.113 + 0.0032 atoms - sum)²`.

**Example:**

```ada
R : constant Joback.Result := Joback.Joback_Pc (Atoms, Sum);
```

### Joback_Vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point.

**Call:** `Joback.Joback_Vc (Sum)`. Generic package `Ricemath_Chem_Props.Joback`, instantiated as `Joback`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the Joback group sum for critical volume (finite).

**Units:** Critical molar volume (m³/mol) (Joback). A temperature is in K unless the inputs name your unit.

**Result:** The critical volume in m³/mol.

**Errors:** The call does not raise an exception. `sum` is not finite, or the result is below 0 or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Joback: `(17.5 + sum) * 1e-6`.

**Example:**

```ada
R : constant Joback.Result := Joback.Joback_Vc (Sum);
```

### Joback_Hf

**In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.

**Call:** `Joback.Joback_Hf (Sum)`. Generic package `Ricemath_Chem_Props.Joback`, instantiated as `Joback`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the Joback group sum for enthalpy of formation (finite).

**Units:** Enthalpy of formation (J/mol) (Joback). A temperature is in K unless the inputs name your unit.

**Result:** The enthalpy of formation in J/mol. It can be negative.

**Errors:** The call does not raise an exception. `sum` is not finite, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Joback: `(68.29 + sum) * 1e3`.

**Example:**

```ada
R : constant Joback.Result := Joback.Joback_Hf (Sum);
```

### Joback_Gf

**In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.

**Call:** `Joback.Joback_Gf (Sum)`. Generic package `Ricemath_Chem_Props.Joback`, instantiated as `Joback`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the Joback group sum for Gibbs energy (finite).

**Units:** Gibbs energy of formation (J/mol) (Joback). A temperature is in K unless the inputs name your unit.

**Result:** The Gibbs energy of formation in J/mol. It can be negative.

**Errors:** The call does not raise an exception. `sum` is not finite, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Joback: `(53.88 + sum) * 1e3`.

**Example:**

```ada
R : constant Joback.Result := Joback.Joback_Gf (Sum);
```

### Joback_Hvap

**In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.

**Call:** `Joback.Joback_Hvap (Sum)`. Generic package `Ricemath_Chem_Props.Joback`, instantiated as `Joback`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the Joback group sum for enthalpy of vaporization (finite).

**Units:** Enthalpy of vaporization (J/mol) (Joback). A temperature is in K unless the inputs name your unit.

**Result:** The enthalpy of vaporization in J/mol.

**Errors:** The call does not raise an exception. `sum` is not finite, or the result is below 0 or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Joback: `(15.30 + sum) * 1e3`.

**Example:**

```ada
R : constant Joback.Result := Joback.Joback_Hvap (Sum);
```

### Joback_Hfus

**In plain words:** Estimates the heat that melts one mole of a solid at its melting point.

**Call:** `Joback.Joback_Hfus (Sum)`. Generic package `Ricemath_Chem_Props.Joback`, instantiated as `Joback`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the Joback group sum for enthalpy of fusion (finite).

**Units:** Enthalpy of fusion (J/mol) (Joback). A temperature is in K unless the inputs name your unit.

**Result:** The enthalpy of fusion in J/mol.

**Errors:** The call does not raise an exception. `sum` is not finite, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Joback: `(-0.88 + sum) * 1e3`.

**Example:**

```ada
R : constant Joback.Result := Joback.Joback_Hfus (Sum);
```

### Joback_Cp

**In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.

**Call:** `Joback.Joback_Cp (Sums, T)`. Generic package `Ricemath_Chem_Props.Joback`, instantiated as `Joback`. Parameters: `Sums`: `Heat_Sums`; `T`: `Real`.

**Inputs:** `sums`: four Joback group sums for the heat-capacity terms (finite). `t`: temperature in K (above 0).

**Units:** Ideal-gas heat capacity (J/(mol K)) (Joback). A temperature is in K unless the inputs name your unit.

**Result:** The heat capacity in J/(mol K).

**Errors:** The call does not raise an exception. A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Joback: a polynomial of the third degree in the temperature.

**Example:**

```ada
R : constant Joback.Result := Joback.Joback_Cp (Sums, T);
```

### Joback_Viscosity

**In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.

**Call:** `Joback.Joback_Viscosity (Mw, Sums, T)`. Generic package `Ricemath_Chem_Props.Joback`, instantiated as `Joback`. Parameters: `Mw, T`: `Real`; `Sums`: `Viscosity_Sums`.

**Inputs:** `mw`: molar mass in g/mol (above 0). `sums`: two Joback group sums for viscosity (finite). `t`: temperature in K (above 0).

**Units:** Liquid viscosity (Pa s) (Joback). A temperature is in K unless the inputs name your unit.

**Result:** The viscosity in Pa s.

**Errors:** The call does not raise an exception. An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Joback: `mw * exp((s0 - 597.82) / t + s1 - 11.202)`.

**Example:**

```ada
R : constant Joback.Result := Joback.Joback_Viscosity (Mw, Sums, T);
```

<!-- Viscosity and thermal conductivity -->

### Letsou_Stiel_Viscosity

**In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.

**Call:** `Transport.Letsou_Stiel_Viscosity (Tc, Pc, Omega, Mw, T)`. Generic package `Ricemath_Chem_Props.Transport`, instantiated as `Transport`. Parameters: `Tc, Pc, Omega, Mw, T`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0).

**Units:** Liquid viscosity (Pa s) (Letsou-Stiel). A temperature is in K unless the inputs name your unit.

**Result:** The viscosity in Pa s.

**Errors:** The call does not raise an exception. An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method). The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Letsou-Stiel correlation with the reduced temperature.

**Example:**

```ada
R : constant Transport.Result := Transport.Letsou_Stiel_Viscosity (Tc, Pc, Omega, Mw, T);
```

### Chapman_Enskog_Viscosity

**In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.

**Call:** `Transport.Chapman_Enskog_Viscosity (Mw, Sigma, Eps_K, T)`. Generic package `Ricemath_Chem_Props.Transport`, instantiated as `Transport`. Parameters: `Mw, Sigma, Eps_K, T`: `Real`.

**Inputs:** `mw`: molar mass in g/mol (above 0). `sigma`: molecule diameter in angstrom (above 0). `eps_k`: energy ratio ε/k in K (above 0). `t`: temperature in K (above 0).

**Units:** Gas viscosity (Pa s) (Chapman-Enskog/Neufeld). A temperature is in K unless the inputs name your unit.

**Result:** The viscosity in Pa s.

**Errors:** The call does not raise an exception. An input is not finite, an input is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Chapman-Enskog equation with the collision integral of Neufeld.

**Example:**

```ada
R : constant Transport.Result := Transport.Chapman_Enskog_Viscosity (Mw, Sigma, Eps_K, T);
```

### Sato_Riedel_Conductivity

**In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.

**Call:** `Transport.Sato_Riedel_Conductivity (Tc, Tb, Mw, T)`. Generic package `Ricemath_Chem_Props.Transport`, instantiated as `Transport`. Parameters: `Tc, Tb, Mw, T`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `tb`: normal boiling point in K (above 0, below `tc`). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0, not above `tc`).

**Units:** Liquid thermal conductivity (W/(m K)) (Sato-Riedel). A temperature is in K unless the inputs name your unit.

**Result:** The thermal conductivity in W/(m K).

**Errors:** The call does not raise an exception. An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Sato-Riedel correlation.

**Example:**

```ada
R : constant Transport.Result := Transport.Sato_Riedel_Conductivity (Tc, Tb, Mw, T);
```

### Eucken_Conductivity

**In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.

**Call:** `Transport.Eucken_Conductivity (Mw, Cv, Eta)`. Generic package `Ricemath_Chem_Props.Transport`, instantiated as `Transport`. Parameters: `Mw, Cv, Eta`: `Real`.

**Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0).

**Units:** Gas thermal conductivity (W/(m K)) (Eucken). A temperature is in K unless the inputs name your unit.

**Result:** The thermal conductivity in W/(m K).

**Errors:** The call does not raise an exception. An input is not finite, an input is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Eucken relation, `k = eta (cv + 2.25 R) / M`.

**Example:**

```ada
R : constant Transport.Result := Transport.Eucken_Conductivity (Mw, Cv, Eta);
```

### Eucken_Modified_Conductivity

**In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.

**Call:** `Transport.Eucken_Modified_Conductivity (Mw, Cv, Eta)`. Generic package `Ricemath_Chem_Props.Transport`, instantiated as `Transport`. Parameters: `Mw, Cv, Eta`: `Real`.

**Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0).

**Units:** Gas thermal conductivity (W/(m K)) (Modified Eucken). A temperature is in K unless the inputs name your unit.

**Result:** The thermal conductivity in W/(m K).

**Errors:** The call does not raise an exception. An input is not finite, an input is 0 or less, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The modified Eucken relation, `k = eta (1.32 cv + 1.77 R) / M`.

**Example:**

```ada
R : constant Transport.Result := Transport.Eucken_Modified_Conductivity (Mw, Cv, Eta);
```

<!-- Liquid molar volume -->

### Rackett_Volume

**In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.

**Call:** `Density.Rackett_Volume (Tc, Pc, Zra, T)`. Generic package `Ricemath_Chem_Props.Density`, instantiated as `Density`. Parameters: `Tc, Pc, Zra, T`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `zra`: the Rackett factor (above 0, no unit). `t`: temperature in K (above 0, not above `tc`).

**Units:** Saturated liquid molar volume (m³/mol) (Rackett). A temperature is in K unless the inputs name your unit.

**Result:** The molar volume in m³/mol.

**Errors:** The call does not raise an exception. An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Spencer-Danner form of the Rackett equation.

**Example:**

```ada
R : constant Density.Result := Density.Rackett_Volume (Tc, Pc, Zra, T);
```

### Rackett_Volume_Ref

**In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.

**Call:** `Density.Rackett_Volume_Ref (Tc, Zra, T_Ref, V_Ref, T)`. Generic package `Ricemath_Chem_Props.Density`, instantiated as `Density`. Parameters: `Tc, Zra, T_Ref, V_Ref, T`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `zra`: the Rackett factor (above 0). `t_ref`: the known temperature in K (above 0, not above `tc`). `v_ref`: the volume at `t_ref` in m³/mol (above 0). `t`: new temperature in K (above 0, not above `tc`).

**Units:** Saturated liquid molar volume (m³/mol) (Rackett). A temperature is in K unless the inputs name your unit.

**Result:** The molar volume at `t` in m³/mol.

**Errors:** The call does not raise an exception. An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The Rackett equation, scaled by the known volume at the reference temperature.

**Example:**

```ada
R : constant Density.Result := Density.Rackett_Volume_Ref (Tc, Zra, T_Ref, V_Ref, T);
```

### Costald_Volume

**In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.

**Call:** `Density.Costald_Volume (Tc, V_Star, Omega, T)`. Generic package `Ricemath_Chem_Props.Density`, instantiated as `Density`. Parameters: `Tc, V_Star, Omega, T`: `Real`.

**Inputs:** `tc`: critical temperature in K (above 0). `v_star`: the characteristic volume in m³/mol (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0). The ratio `t / tc` must be from 0.25 to 0.95.

**Units:** Saturated liquid molar volume (m³/mol) (COSTALD). A temperature is in K unless the inputs name your unit.

**Result:** The molar volume in m³/mol.

**Errors:** The call does not raise an exception. An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The COSTALD equation of Hankinson and Thomson.

**Example:**

```ada
R : constant Density.Result := Density.Costald_Volume (Tc, V_Star, Omega, T);
```

<!-- Lydersen critical constants -->

### Lydersen_Tc

**In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.

**Call:** `Lydersen.Lydersen_Tc (Tb, Sum)`. Generic package `Ricemath_Chem_Props.Lydersen`, instantiated as `Lydersen`. Parameters: `Tb, Sum`: `Real`.

**Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Lydersen group sum (finite).

**Units:** Critical temperature (K) (Lydersen). A temperature is in K unless the inputs name your unit.

**Result:** The critical temperature in K.

**Errors:** The call does not raise an exception. An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Lydersen: `tb / (0.567 + sum - sum²)`.

**Example:**

```ada
R : constant Lydersen.Result := Lydersen.Lydersen_Tc (Tb, Sum);
```

### Lydersen_Pc

**In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.

**Call:** `Lydersen.Lydersen_Pc (Mw, Sum)`. Generic package `Ricemath_Chem_Props.Lydersen`, instantiated as `Lydersen`. Parameters: `Mw, Sum`: `Real`.

**Inputs:** `mw`: molar mass in g/mol (above 0). `sum`: the Lydersen group sum (finite).

**Units:** Critical pressure (Pa) (Lydersen). A temperature is in K unless the inputs name your unit.

**Result:** The critical pressure in Pa.

**Errors:** The call does not raise an exception. An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Lydersen: `101325 mw / (0.34 + sum)²`.

**Example:**

```ada
R : constant Lydersen.Result := Lydersen.Lydersen_Pc (Mw, Sum);
```

### Lydersen_Vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point.

**Call:** `Lydersen.Lydersen_Vc (Sum)`. Generic package `Ricemath_Chem_Props.Lydersen`, instantiated as `Lydersen`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the Lydersen group sum (finite).

**Units:** Critical molar volume (m³/mol) (Lydersen). A temperature is in K unless the inputs name your unit.

**Result:** The critical volume in m³/mol.

**Errors:** The call does not raise an exception. `sum` is not finite, or the result is 0 or less or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Lydersen: `(40 + sum) * 1e-6`.

**Example:**

```ada
R : constant Lydersen.Result := Lydersen.Lydersen_Vc (Sum);
```

<!-- Constantinou-Gani group methods -->

### Cg_Tc

**In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.

**Call:** `Constantinou_Gani.Cg_Tc (Sum)`. Generic package `Ricemath_Chem_Props.Constantinou_Gani`, instantiated as `Constantinou_Gani`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the group sum (finite, above 0).

**Units:** Critical temperature (K) (Constantinou-Gani). A temperature is in K unless the inputs name your unit.

**Result:** The critical temperature in K.

**Errors:** The call does not raise an exception. `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Constantinou-Gani: `181.128 ln(sum)`.

**Example:**

```ada
R : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Tc (Sum);
```

### Cg_Pc

**In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.

**Call:** `Constantinou_Gani.Cg_Pc (Sum)`. Generic package `Ricemath_Chem_Props.Constantinou_Gani`, instantiated as `Constantinou_Gani`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the group sum (finite).

**Units:** Critical pressure (Pa) (Constantinou-Gani). A temperature is in K unless the inputs name your unit.

**Result:** The critical pressure in Pa.

**Errors:** The call does not raise an exception. `sum` is not finite, or the result is 0 or less or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Constantinou-Gani: `(1 / (sum + 0.10022)² + 1.3705) * 1e5`.

**Example:**

```ada
R : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Pc (Sum);
```

### Cg_Vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.

**Call:** `Constantinou_Gani.Cg_Vc (Sum)`. Generic package `Ricemath_Chem_Props.Constantinou_Gani`, instantiated as `Constantinou_Gani`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the group sum (finite).

**Units:** Critical molar volume (m³/mol) (Constantinou-Gani). A temperature is in K unless the inputs name your unit.

**Result:** The critical volume in m³/mol.

**Errors:** The call does not raise an exception. `sum` is not finite, or the result is 0 or less or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Constantinou-Gani: `(sum - 0.00435) * 1e-3`.

**Example:**

```ada
R : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Vc (Sum);
```

### Cg_Tb

**In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.

**Call:** `Constantinou_Gani.Cg_Tb (Sum)`. Generic package `Ricemath_Chem_Props.Constantinou_Gani`, instantiated as `Constantinou_Gani`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the group sum (finite, above 0).

**Units:** Normal boiling temperature (K) (Constantinou-Gani). A temperature is in K unless the inputs name your unit.

**Result:** The normal boiling point in K.

**Errors:** The call does not raise an exception. `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Constantinou-Gani: `204.359 ln(sum)`.

**Example:**

```ada
R : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Tb (Sum);
```

### Cg_Tm

**In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.

**Call:** `Constantinou_Gani.Cg_Tm (Sum)`. Generic package `Ricemath_Chem_Props.Constantinou_Gani`, instantiated as `Constantinou_Gani`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the group sum (finite, above 0).

**Units:** Melting temperature (K) (Constantinou-Gani). A temperature is in K unless the inputs name your unit.

**Result:** The melting point in K.

**Errors:** The call does not raise an exception. `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Constantinou-Gani: `102.425 ln(sum)`.

**Example:**

```ada
R : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Tm (Sum);
```

### Cg_Omega

**In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.

**Call:** `Constantinou_Gani.Cg_Omega (Sum)`. Generic package `Ricemath_Chem_Props.Constantinou_Gani`, instantiated as `Constantinou_Gani`. Parameters: `Sum`: `Real`.

**Inputs:** `sum`: the group sum (finite, above 0).

**Units:** Acentric factor (unitless) (Constantinou-Gani-O'Connell). A temperature is in K unless the inputs name your unit.

**Result:** The acentric factor. It has no unit.

**Errors:** The call does not raise an exception. `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** Constantinou-Gani: `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`.

**Example:**

```ada
R : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Omega (Sum);
```

<!-- Group sums -->

### Group_Sum

**In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.

**Call:** `Groups.Group_Sum (Counts, Values)`. Generic package `Ricemath_Chem_Props.Groups`, instantiated as `Groups`. Parameters: `Counts, Values`: `Contributions`.

**Inputs:** `counts`: how many groups of each kind (finite, not below 0; fractions are allowed). `values`: the amount of each kind (finite; the same length as `counts`).

**Units:** Weighted contribution sum (contribution units). A temperature is in K unless the inputs name your unit.

**Result:** The sum of each count times its amount. An empty list gives 0.

**Errors:** The call does not raise an exception. A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The sum of `counts[k] * values[k]`, added in order.

**Example:**

```ada
R : constant Groups.Result := Groups.Group_Sum (Counts, Values);
```

<!-- Coefficient records -->

### Parse_Record

**In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.

**Call:** `Loader.Parse_Record (Text)`. Generic package `Ricemath_Chem_Props.Loader`, instantiated as `Loader`. Parameters: `Text`: `String`.

**Inputs:** `line`: text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin`.

**Units:** Optional borrowed record (no numeric unit). A temperature is in K unless the inputs name your unit.

**Result:** A record, or nothing for an empty line or a line that starts with `#`.

**Errors:** The call does not raise an exception. The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The function splits the line, checks each field in order and keeps the coefficients in the record.

**Example:**

```ada
R : constant Loader.Parse_Result := Loader.Parse_Record (Text);
```

### Record_Eval

**In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.

**Call:** `Loader.Record_Eval (Rec, T)`. Generic package `Ricemath_Chem_Props.Loader`, instantiated as `Loader`. Parameters: `Rec`: `Line_Record`; `T`: `Real`.

**Inputs:** `record`: a record from `parse_record`. `t`: temperature in K (above 0, from `tmin` to `tmax` of the record).

**Units:** Property (selected form's units). A temperature is in K unless the inputs name your unit.

**Result:** The property, in the unit of the coefficients of the record.

**Errors:** The call does not raise an exception. `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The function calls the function of the form of the record (Antoine, Wagner, DIPPR, NASA 7 or Shomate).

**Example:**

```ada
R : constant Loader.Result := Loader.Record_Eval (Rec, T);
```

<!-- Compound keys -->

### Is_Inchikey

**In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.

**Call:** `Ricemath_Chem_Props.Compound.Is_Inchikey (Key)`. The package `Ricemath_Chem_Props.Compound` is not generic. Parameters: `Key`: `String`.

**Inputs:** `key`: the text to check.

**Units:** Format match (unitless). A temperature is in K unless the inputs name your unit.

**Result:** True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists.

**Errors:** It never fails. It gives false for a text of the wrong form. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The function checks the length and the character classes of the three parts of the key.

**Example:**

```ada
R : constant Boolean := Ricemath_Chem_Props.Compound.Is_Inchikey (Key);
```

A compound key has a name, an optional InChIKey and an optional PubChem CID. Use `Is_Ok (R)` to test the result of `New_Compound`. `Value (R)` gives the key and `Error_Of (R)` gives the error. These access functions read a key: `Name (C)`, `Has_Key (C)`, `Inchikey (C)` and `Cid (C)`. They do not fail.

### New_Compound

**In plain words:** Makes a checked key for a chemical from its name and, if you have them, its InChIKey and PubChem CID. Use it to label your records.

**Call:** `Ricemath_Chem_Props.Compound.New_Compound (Name, Inchikey, Has_Inchikey, Cid)`. The package `Ricemath_Chem_Props.Compound` is not generic. Parameters: `Name, Inchikey`: `String`; `Has_Inchikey`: `Boolean`; `Cid`: `Optional_Cid`.

**Inputs:** `name`: the name of the chemical (not empty, not only white space). `inchikey`: an InChIKey or nothing (must pass `is_inchikey`). `cid`: a PubChem CID or nothing (above 0).

**Units:** no unit. A temperature is in K unless the inputs name your unit.

**Result:** A key that holds the name and the identifiers.

**Errors:** The name is empty, the InChIKey has the wrong form, or the CID is 0. The `Err.Kind` is `Invalid_Input` for a bad input and `No_Value` for a result that is not a value.

**Formula:** The function checks the name, then the InChIKey, then the CID, and keeps them without a copy.

**Example:**

```ada
R : constant Ricemath_Chem_Props.Compound.Result := Ricemath_Chem_Props.Compound.New_Compound (Name, Inchikey, Has_Inchikey, Cid);
```


## Inverse functions

Instantiate `Ricemath_Chem_Props.Inverse (Long_Float)` as `Inverse`. Supply caller coefficients and a temperature interval. A 64-interval grid checks monotonicity and finds a bracket; bisection finds the temperature.

### Wagner_Temperature

**Call:** `Inverse.Wagner_Temperature (Coef, Tc, Pc, P, T_Lo, T_Hi)`. The coefficient array has 4 entries.

**Units:** The result and temperature bounds are in K. `P` uses the same pressure unit as `Pc`; `Tc` is in K.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Critical temperature and pressure and the target pressure must be positive and finite; `T_Hi <= Tc`. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Wagner_Temperature (Coef, Tc, Pc, P, T_Lo, T_Hi);
```

### Wagner36_Temperature

**Call:** `Inverse.Wagner36_Temperature (Coef, Tc, Pc, P, T_Lo, T_Hi)`. The coefficient array has 4 entries.

**Units:** The result and temperature bounds are in K. `P` uses the same pressure unit as `Pc`; `Tc` is in K.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Critical temperature and pressure and the target pressure must be positive and finite; `T_Hi <= Tc`. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Wagner36_Temperature (Coef, Tc, Pc, P, T_Lo, T_Hi);
```

### Dippr_100_Temperature

**Call:** `Inverse.Dippr_100_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 5 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_100_Temperature (C, Y, T_Lo, T_Hi);
```

### Dippr_101_Temperature

**Call:** `Inverse.Dippr_101_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 5 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_101_Temperature (C, Y, T_Lo, T_Hi);
```

### Dippr_102_Temperature

**Call:** `Inverse.Dippr_102_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 4 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_102_Temperature (C, Y, T_Lo, T_Hi);
```

### Dippr_104_Temperature

**Call:** `Inverse.Dippr_104_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 5 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_104_Temperature (C, Y, T_Lo, T_Hi);
```

### Dippr_105_Temperature

**Call:** `Inverse.Dippr_105_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 4 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_105_Temperature (C, Y, T_Lo, T_Hi);
```

### Dippr_106_Temperature

**Call:** `Inverse.Dippr_106_Temperature (C, Tc, Y, T_Lo, T_Hi)`. The coefficient array has 5 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. `Tc` must be positive and finite and `T_Hi <= Tc`. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_106_Temperature (C, Tc, Y, T_Lo, T_Hi);
```

### Dippr_107_Temperature

**Call:** `Inverse.Dippr_107_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 5 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_107_Temperature (C, Y, T_Lo, T_Hi);
```

## Simple mixture rules

Instantiate `Ricemath_Chem_Props.Mixture (Long_Float)` as `Mixture`. Supply caller component values; no property table is included.

### Kay_Tc

**Call:** `Mixture.Kay_Tc (X, Tc)`.

**Units:** Critical temperature in K.

**Errors:** `Invalid_Input` for a violated input rule. Fractions must be nonempty, finite, nonnegative, and sum to one within 1e-9. Component temperatures must be positive and finite; the vectors must have equal lengths. `No_Value` for an unrepresentable result.

**Example:** With caller inputs in scope:

```ada
R : constant Mixture.Result := Mixture.Kay_Tc (X, Tc);
```

### Kay_Pc

**Call:** `Mixture.Kay_Pc (X, Pc)`.

**Units:** The pressure unit of the component values.

**Errors:** `Invalid_Input` for a violated input rule. Fractions must be nonempty, finite, nonnegative, and sum to one within 1e-9. Component pressures must be positive and finite; the vectors must have equal lengths. `No_Value` for an unrepresentable result.

**Example:** With caller inputs in scope:

```ada
R : constant Mixture.Result := Mixture.Kay_Pc (X, Pc);
```

### Kay_Omega

**Call:** `Mixture.Kay_Omega (X, Omega)`.

**Units:** Dimensionless acentric factor.

**Errors:** `Invalid_Input` for a violated input rule. Fractions must be nonempty, finite, nonnegative, and sum to one within 1e-9. Component acentric factors must be finite; the vectors must have equal lengths. `No_Value` for an unrepresentable result.

**Example:** With caller inputs in scope:

```ada
R : constant Mixture.Result := Mixture.Kay_Omega (X, Omega);
```

### Lorentz_Sigma

**Call:** `Mixture.Lorentz_Sigma (Sigma_I, Sigma_J)`.

**Units:** The length unit of the two component diameters.

**Errors:** `Invalid_Input` for a violated input rule. Both diameters must be positive and finite. `No_Value` for an unrepresentable result.

**Example:** With caller inputs in scope:

```ada
R : constant Mixture.Result := Mixture.Lorentz_Sigma (Sigma_I, Sigma_J);
```

### Berthelot_Epsilon

**Call:** `Mixture.Berthelot_Epsilon (Eps_I, Eps_J, K_Ij)`.

**Units:** The energy unit of the component epsilon values.

**Errors:** `Invalid_Input` for a violated input rule. Epsilon values must be finite and nonnegative; K_Ij must be finite and less than one. `No_Value` for an unrepresentable result.

**Example:** With caller inputs in scope:

```ada
R : constant Mixture.Result := Mixture.Berthelot_Epsilon (Eps_I, Eps_J, K_Ij);
```

## Numbers with an uncertainty

The [guide for numbers with an uncertainty](guide/numbers-with-an-uncertainty.md) shows this call in each language.

Some numbers come from a measurement. A measured number is a `Measured` record: a `Value` and a `Std_Dev`. A `Std_Dev` of 0.0 is an exact number. Plain calls do not change: the same signatures, the same result types, the same result bits and the same errors. This part adds a second call under the same name. At present `Antoine_Pressure` and `Antoine_Temperature` have it. The other functions are still plain only. The Rust crate names the measured forms antoine_pressure_u, antoine_pressure_propagate, antoine_temperature_u and antoine_temperature_propagate; in Ada they are these overloads, and the gradient is in the result.

Both calls side by side, with the plain call first:

```ada
Plain : constant Vapor.Result :=
  Vapor.Antoine_Pressure (5.0, 1200.0, -40.0, 350.0);

Meas : constant Vapor.U.Propagated :=
  Vapor.Antoine_Pressure
    (Vapor.U.Measured'(5.0, 0.01), Vapor.U.Measured'(1200.0, 5.0),
     Vapor.U.Measured'(-40.0, 0.5), Vapor.U.Measured'(350.0, 0.5));
```

Give the measured numbers in the same order as the plain arguments. An optional last argument, `R`, is a correlation matrix (`Vapor.U.Matrix_Access`); without it the inputs are independent. The variance of the output is the sum over i and j of `g(i) g(j) u(i) u(j) r(i,j)`, with `g` the gradient. `Meas.Gradient` holds `g`, one entry for each input.

`Meas.Result` is an output. `Vapor.U.Value` and `Vapor.U.Std_Dev` read it. `Vapor.U.Available` tells if it has a value. `Vapor.U.Note_Of` gives its note, and `Vapor.U.Image` writes the note as text: an empty text, `near_limit: t` (the nominal input is valid, but its range is within two standard deviations; the result is complete) or `unavailable: <reason>`. Reading `Value` or `Std_Dev` of an unavailable output raises `Vapor.U.Unavailable_Value`.

An invalid `Std_Dev` (negative, infinite or not a number), a bad correlation matrix and every error of the plain call raise `Vapor.U.Uncertain_Error`. For a bad `Std_Dev` the message names `std_dev`. Otherwise the message is the plain message.

### antoine_pressure_u

**In plain words:** The same calculation as [`antoine_pressure`](#antoine_pressure), for numbers that come with an uncertainty.

**Call:** `Vapor.Antoine_Pressure (A, B, C, T)` with four `Vapor.U.Measured` values.

### antoine_pressure_propagate

**In plain words:** The lower-level form of [`antoine_pressure_u`](#antoine_pressure_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### antoine_temperature_u

**In plain words:** The same calculation as [`antoine_temperature`](#antoine_temperature), for numbers that come with an uncertainty.

**Call:** `Vapor.Antoine_Temperature (A, B, C, P)` with four `Vapor.U.Measured` values.

### antoine_temperature_propagate

**In plain words:** The lower-level form of [`antoine_temperature_u`](#antoine_temperature_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### Measured forms of the group, density and Joback functions

**In plain words:** These functions also take `U.Measured` values (a value and a standard deviation) in the same order as the plain call, with an optional last argument `R`. Each returns a `U.Propagated`: the value, the standard deviation, the gradient and the note. The value has the same bits as the plain result.

**Call:** `Constantinou_Gani.Cg_Tc`, `Cg_Pc`, `Cg_Vc`, `Cg_Tb`, `Cg_Tm`, `Cg_Omega`; `Density.Rackett_Volume`, `Rackett_Volume_Ref`, `Costald_Volume`; `Joback.Joback_Tb`, `Joback_Tm`, `Joback_Tc`, `Joback_Pc`, `Joback_Vc`, `Joback_Hf`, `Joback_Gf`, `Joback_Hvap`, `Joback_Hfus`; `Lydersen.Lydersen_Tc`, `Lydersen_Pc`, `Lydersen_Vc`; `Mixture.Lorentz_Sigma`, `Berthelot_Epsilon`; `Transport.Letsou_Stiel_Viscosity`, `Chapman_Enskog_Viscosity`, `Sato_Riedel_Conductivity`, `Eucken_Conductivity`, `Eucken_Modified_Conductivity`; `Vaporization.Watson_Enthalpy`, `Pitzer_Enthalpy`, `Riedel_Enthalpy`, `Chen_Enthalpy`; `Vapor_Cs.Lee_Kesler_Pressure`, `Ambrose_Walton_Pressure`, `Acentric_Factor`, `Lee_Kesler_Acentric`; `Loader.Record_Eval` (one measured `T`; the gradient is the slope in `T`). Each package has its own `U` package. Every function of the C header that has a `_u` or `_propagate` form now has a `Measured` overload in Ada.

### Plain and measured calls of each function

Each function below has a plain call and a call with measured numbers. The names `A` and `MA` stand for your own values: a `Real` and a `U.Measured`. The measured call gives a `U.Propagated`.

### cg_tc_u

**In plain words:** The same calculation as [`cg_tc`](#cg_tc), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Tc (Sum);
Meas  : constant Constantinou_Gani.U.Propagated := Constantinou_Gani.Cg_Tc (MSum);
```

### cg_tc_propagate

**In plain words:** The lower-level form of [`cg_tc_u`](#cg_tc_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### cg_pc_u

**In plain words:** The same calculation as [`cg_pc`](#cg_pc), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Pc (Sum);
Meas  : constant Constantinou_Gani.U.Propagated := Constantinou_Gani.Cg_Pc (MSum);
```

### cg_pc_propagate

**In plain words:** The lower-level form of [`cg_pc_u`](#cg_pc_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### cg_vc_u

**In plain words:** The same calculation as [`cg_vc`](#cg_vc), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Vc (Sum);
Meas  : constant Constantinou_Gani.U.Propagated := Constantinou_Gani.Cg_Vc (MSum);
```

### cg_vc_propagate

**In plain words:** The lower-level form of [`cg_vc_u`](#cg_vc_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### cg_tb_u

**In plain words:** The same calculation as [`cg_tb`](#cg_tb), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Tb (Sum);
Meas  : constant Constantinou_Gani.U.Propagated := Constantinou_Gani.Cg_Tb (MSum);
```

### cg_tb_propagate

**In plain words:** The lower-level form of [`cg_tb_u`](#cg_tb_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### cg_tm_u

**In plain words:** The same calculation as [`cg_tm`](#cg_tm), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Tm (Sum);
Meas  : constant Constantinou_Gani.U.Propagated := Constantinou_Gani.Cg_Tm (MSum);
```

### cg_tm_propagate

**In plain words:** The lower-level form of [`cg_tm_u`](#cg_tm_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### cg_omega_u

**In plain words:** The same calculation as [`cg_omega`](#cg_omega), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Constantinou_Gani.Result := Constantinou_Gani.Cg_Omega (Sum);
Meas  : constant Constantinou_Gani.U.Propagated := Constantinou_Gani.Cg_Omega (MSum);
```

### cg_omega_propagate

**In plain words:** The lower-level form of [`cg_omega_u`](#cg_omega_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### rackett_volume_u

**In plain words:** The same calculation as [`rackett_volume`](#rackett_volume), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Density.Result := Density.Rackett_Volume (Tc, Pc, Zra, T);
Meas  : constant Density.U.Propagated := Density.Rackett_Volume (MTc, MPc, MZra, MT);
```

### rackett_volume_propagate

**In plain words:** The lower-level form of [`rackett_volume_u`](#rackett_volume_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### rackett_volume_ref_u

**In plain words:** The same calculation as [`rackett_volume_ref`](#rackett_volume_ref), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Density.Result := Density.Rackett_Volume_Ref (Tc, Zra, T_Ref, V_Ref, T);
Meas  : constant Density.U.Propagated := Density.Rackett_Volume_Ref (MTc, MZra, MT_Ref, MV_Ref, MT);
```

### rackett_volume_ref_propagate

**In plain words:** The lower-level form of [`rackett_volume_ref_u`](#rackett_volume_ref_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### costald_volume_u

**In plain words:** The same calculation as [`costald_volume`](#costald_volume), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Density.Result := Density.Costald_Volume (Tc, V_Star, Omega, T);
Meas  : constant Density.U.Propagated := Density.Costald_Volume (MTc, MV_Star, MOmega, MT);
```

### costald_volume_propagate

**In plain words:** The lower-level form of [`costald_volume_u`](#costald_volume_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### joback_tc_u

**In plain words:** The same calculation as [`joback_tc`](#joback_tc), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Joback.Result := Joback.Joback_Tc (Tb, Sum);
Meas  : constant Joback.U.Propagated := Joback.Joback_Tc (MTb, MSum);
```

### joback_tc_propagate

**In plain words:** The lower-level form of [`joback_tc_u`](#joback_tc_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### joback_pc_u

**In plain words:** The same calculation as [`joback_pc`](#joback_pc), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Joback.Result := Joback.Joback_Pc (Atoms, Sum);
Meas  : constant Joback.U.Propagated := Joback.Joback_Pc (MAtoms, MSum);
```

### joback_pc_propagate

**In plain words:** The lower-level form of [`joback_pc_u`](#joback_pc_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### joback_tb_u

**In plain words:** The same calculation as [`joback_tb`](#joback_tb), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Joback.Result := Joback.Joback_Tb (Sum);
Meas  : constant Joback.U.Propagated := Joback.Joback_Tb (MSum);
```

### joback_tb_propagate

**In plain words:** The lower-level form of [`joback_tb_u`](#joback_tb_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### joback_tm_u

**In plain words:** The same calculation as [`joback_tm`](#joback_tm), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Joback.Result := Joback.Joback_Tm (Sum);
Meas  : constant Joback.U.Propagated := Joback.Joback_Tm (MSum);
```

### joback_tm_propagate

**In plain words:** The lower-level form of [`joback_tm_u`](#joback_tm_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### joback_vc_u

**In plain words:** The same calculation as [`joback_vc`](#joback_vc), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Joback.Result := Joback.Joback_Vc (Sum);
Meas  : constant Joback.U.Propagated := Joback.Joback_Vc (MSum);
```

### joback_vc_propagate

**In plain words:** The lower-level form of [`joback_vc_u`](#joback_vc_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### joback_hf_u

**In plain words:** The same calculation as [`joback_hf`](#joback_hf), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Joback.Result := Joback.Joback_Hf (Sum);
Meas  : constant Joback.U.Propagated := Joback.Joback_Hf (MSum);
```

### joback_hf_propagate

**In plain words:** The lower-level form of [`joback_hf_u`](#joback_hf_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### joback_gf_u

**In plain words:** The same calculation as [`joback_gf`](#joback_gf), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Joback.Result := Joback.Joback_Gf (Sum);
Meas  : constant Joback.U.Propagated := Joback.Joback_Gf (MSum);
```

### joback_gf_propagate

**In plain words:** The lower-level form of [`joback_gf_u`](#joback_gf_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### joback_hvap_u

**In plain words:** The same calculation as [`joback_hvap`](#joback_hvap), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Joback.Result := Joback.Joback_Hvap (Sum);
Meas  : constant Joback.U.Propagated := Joback.Joback_Hvap (MSum);
```

### joback_hvap_propagate

**In plain words:** The lower-level form of [`joback_hvap_u`](#joback_hvap_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### joback_hfus_u

**In plain words:** The same calculation as [`joback_hfus`](#joback_hfus), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Joback.Result := Joback.Joback_Hfus (Sum);
Meas  : constant Joback.U.Propagated := Joback.Joback_Hfus (MSum);
```

### joback_hfus_propagate

**In plain words:** The lower-level form of [`joback_hfus_u`](#joback_hfus_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### record_eval_u

**In plain words:** The same calculation as [`record_eval`](#record_eval), for a temperature that comes with an uncertainty.

**Example:**

```ada
Plain : constant Loader.Result := Loader.Record_Eval (Rec, T);
Meas  : constant Loader.U.Propagated := Loader.Record_Eval (Rec, MT);
```

### record_eval_propagate

**In plain words:** The lower-level form of [`record_eval_u`](#record_eval_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### lydersen_tc_u

**In plain words:** The same calculation as [`lydersen_tc`](#lydersen_tc), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Lydersen.Result := Lydersen.Lydersen_Tc (Tb, Sum);
Meas  : constant Lydersen.U.Propagated := Lydersen.Lydersen_Tc (MTb, MSum);
```

### lydersen_tc_propagate

**In plain words:** The lower-level form of [`lydersen_tc_u`](#lydersen_tc_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### lydersen_pc_u

**In plain words:** The same calculation as [`lydersen_pc`](#lydersen_pc), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Lydersen.Result := Lydersen.Lydersen_Pc (Mw, Sum);
Meas  : constant Lydersen.U.Propagated := Lydersen.Lydersen_Pc (MMw, MSum);
```

### lydersen_pc_propagate

**In plain words:** The lower-level form of [`lydersen_pc_u`](#lydersen_pc_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### lydersen_vc_u

**In plain words:** The same calculation as [`lydersen_vc`](#lydersen_vc), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Lydersen.Result := Lydersen.Lydersen_Vc (Sum);
Meas  : constant Lydersen.U.Propagated := Lydersen.Lydersen_Vc (MSum);
```

### lydersen_vc_propagate

**In plain words:** The lower-level form of [`lydersen_vc_u`](#lydersen_vc_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### lorentz_sigma_u

**In plain words:** The same calculation as [`lorentz_sigma`](#lorentz_sigma), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Mixture.Result := Mixture.Lorentz_Sigma (Sigma_I, Sigma_J);
Meas  : constant Mixture.U.Propagated := Mixture.Lorentz_Sigma (MSigma_I, MSigma_J);
```

### lorentz_sigma_propagate

**In plain words:** The lower-level form of [`lorentz_sigma_u`](#lorentz_sigma_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### berthelot_epsilon_u

**In plain words:** The same calculation as [`berthelot_epsilon`](#berthelot_epsilon), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Mixture.Result := Mixture.Berthelot_Epsilon (Eps_I, Eps_J, K_Ij);
Meas  : constant Mixture.U.Propagated := Mixture.Berthelot_Epsilon (MEps_I, MEps_J, MK_Ij);
```

### berthelot_epsilon_propagate

**In plain words:** The lower-level form of [`berthelot_epsilon_u`](#berthelot_epsilon_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### letsou_stiel_viscosity_u

**In plain words:** The same calculation as [`letsou_stiel_viscosity`](#letsou_stiel_viscosity), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Transport.Result := Transport.Letsou_Stiel_Viscosity (Tc, Pc, Omega, Mw, T);
Meas  : constant Transport.U.Propagated := Transport.Letsou_Stiel_Viscosity (MTc, MPc, MOmega, MMw, MT);
```

### letsou_stiel_viscosity_propagate

**In plain words:** The lower-level form of [`letsou_stiel_viscosity_u`](#letsou_stiel_viscosity_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### chapman_enskog_viscosity_u

**In plain words:** The same calculation as [`chapman_enskog_viscosity`](#chapman_enskog_viscosity), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Transport.Result := Transport.Chapman_Enskog_Viscosity (Mw, Sigma, Eps_K, T);
Meas  : constant Transport.U.Propagated := Transport.Chapman_Enskog_Viscosity (MMw, MSigma, MEps_K, MT);
```

### chapman_enskog_viscosity_propagate

**In plain words:** The lower-level form of [`chapman_enskog_viscosity_u`](#chapman_enskog_viscosity_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### sato_riedel_conductivity_u

**In plain words:** The same calculation as [`sato_riedel_conductivity`](#sato_riedel_conductivity), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Transport.Result := Transport.Sato_Riedel_Conductivity (Tc, Tb, Mw, T);
Meas  : constant Transport.U.Propagated := Transport.Sato_Riedel_Conductivity (MTc, MTb, MMw, MT);
```

### sato_riedel_conductivity_propagate

**In plain words:** The lower-level form of [`sato_riedel_conductivity_u`](#sato_riedel_conductivity_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### eucken_conductivity_u

**In plain words:** The same calculation as [`eucken_conductivity`](#eucken_conductivity), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Transport.Result := Transport.Eucken_Conductivity (Mw, Cv, Eta);
Meas  : constant Transport.U.Propagated := Transport.Eucken_Conductivity (MMw, MCv, MEta);
```

### eucken_conductivity_propagate

**In plain words:** The lower-level form of [`eucken_conductivity_u`](#eucken_conductivity_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### eucken_modified_conductivity_u

**In plain words:** The same calculation as [`eucken_modified_conductivity`](#eucken_modified_conductivity), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Transport.Result := Transport.Eucken_Modified_Conductivity (Mw, Cv, Eta);
Meas  : constant Transport.U.Propagated := Transport.Eucken_Modified_Conductivity (MMw, MCv, MEta);
```

### eucken_modified_conductivity_propagate

**In plain words:** The lower-level form of [`eucken_modified_conductivity_u`](#eucken_modified_conductivity_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### lee_kesler_pressure_u

**In plain words:** The same calculation as [`lee_kesler_pressure`](#lee_kesler_pressure), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Vapor_Cs.Result := Vapor_Cs.Lee_Kesler_Pressure (Tc, Pc, Omega, T);
Meas  : constant Vapor_Cs.U.Propagated := Vapor_Cs.Lee_Kesler_Pressure (MTc, MPc, MOmega, MT);
```

### lee_kesler_pressure_propagate

**In plain words:** The lower-level form of [`lee_kesler_pressure_u`](#lee_kesler_pressure_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### ambrose_walton_pressure_u

**In plain words:** The same calculation as [`ambrose_walton_pressure`](#ambrose_walton_pressure), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Vapor_Cs.Result := Vapor_Cs.Ambrose_Walton_Pressure (Tc, Pc, Omega, T);
Meas  : constant Vapor_Cs.U.Propagated := Vapor_Cs.Ambrose_Walton_Pressure (MTc, MPc, MOmega, MT);
```

### ambrose_walton_pressure_propagate

**In plain words:** The lower-level form of [`ambrose_walton_pressure_u`](#ambrose_walton_pressure_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### acentric_factor_u

**In plain words:** The same calculation as [`acentric_factor`](#acentric_factor), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Vapor_Cs.Result := Vapor_Cs.Acentric_Factor (Pc, Psat);
Meas  : constant Vapor_Cs.U.Propagated := Vapor_Cs.Acentric_Factor (MPc, MPsat);
```

### acentric_factor_propagate

**In plain words:** The lower-level form of [`acentric_factor_u`](#acentric_factor_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### lee_kesler_acentric_u

**In plain words:** The same calculation as [`lee_kesler_acentric`](#lee_kesler_acentric), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Vapor_Cs.Result := Vapor_Cs.Lee_Kesler_Acentric (Tc, Pc, Tb);
Meas  : constant Vapor_Cs.U.Propagated := Vapor_Cs.Lee_Kesler_Acentric (MTc, MPc, MTb);
```

### lee_kesler_acentric_propagate

**In plain words:** The lower-level form of [`lee_kesler_acentric_u`](#lee_kesler_acentric_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### watson_enthalpy_u

**In plain words:** The same calculation as [`watson_enthalpy`](#watson_enthalpy), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Vaporization.Result := Vaporization.Watson_Enthalpy (Tc, T_Ref, H_Ref, Exponent, T);
Meas  : constant Vaporization.U.Propagated := Vaporization.Watson_Enthalpy (MTc, MT_Ref, MH_Ref, MExponent, MT);
```

### watson_enthalpy_propagate

**In plain words:** The lower-level form of [`watson_enthalpy_u`](#watson_enthalpy_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### pitzer_enthalpy_u

**In plain words:** The same calculation as [`pitzer_enthalpy`](#pitzer_enthalpy), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Vaporization.Result := Vaporization.Pitzer_Enthalpy (Tc, Omega, T);
Meas  : constant Vaporization.U.Propagated := Vaporization.Pitzer_Enthalpy (MTc, MOmega, MT);
```

### pitzer_enthalpy_propagate

**In plain words:** The lower-level form of [`pitzer_enthalpy_u`](#pitzer_enthalpy_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### riedel_enthalpy_u

**In plain words:** The same calculation as [`riedel_enthalpy`](#riedel_enthalpy), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Vaporization.Result := Vaporization.Riedel_Enthalpy (Tc, Pc, Tb);
Meas  : constant Vaporization.U.Propagated := Vaporization.Riedel_Enthalpy (MTc, MPc, MTb);
```

### riedel_enthalpy_propagate

**In plain words:** The lower-level form of [`riedel_enthalpy_u`](#riedel_enthalpy_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### chen_enthalpy_u

**In plain words:** The same calculation as [`chen_enthalpy`](#chen_enthalpy), for numbers that come with an uncertainty.

**Example:**

```ada
Plain : constant Vaporization.Result := Vaporization.Chen_Enthalpy (Tc, Pc, Tb);
Meas  : constant Vaporization.U.Propagated := Vaporization.Chen_Enthalpy (MTc, MPc, MTb);
```

### chen_enthalpy_propagate

**In plain words:** The lower-level form of [`chen_enthalpy_u`](#chen_enthalpy_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

## Release notes

Version 0.1.1: the first release of the Ada port. It has the public functions of the Rust crate, except the batch functions.

## Licence

MIT or Apache-2.0, at your option.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
