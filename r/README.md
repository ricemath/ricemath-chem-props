# chemprops, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#vb)

## What the library does

chemprops works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
You bring the numbers of your chemical. The library does the maths and gives you the answer.
This R package calls the same C library as the other languages, so the answers are the same.
Each function takes plain numbers and gives one plain number.

## Install

1. Build the C library: `cargo build --release -p ricemath-chem-props-capi`. The file is then in `target/release/`.
2. Install the package from the folder `r/`. Tell R where the library and its header are:

```sh
RICEMATH_CHEM_PROPS_LIBDIR="$PWD/target/release" RICEMATH_CHEM_PROPS_INCLUDE="$PWD/capi/include" R CMD INSTALL r
```

3. Run the tests of the package with `r/tests/run.sh <results-file>`. They need the package `testthat`.

## Quick start

The numbers are invented and describe no fluid. The unit of the result follows the unit of your numbers.

```r
library(ricemathchemprops)
print(lorentz_sigma(3.0, 5.0))
print(antoine_pressure(5.0, 1000.0, 200.0, 25.0), digits = 15)
```

Output:

```
[1] 4
[1] 3.59381366380462
```

## How to read an error

A bad input stops the call with an error of class `chemprops_error`. The message gives the kind, the status, the input and the reason.
The condition also has the fields `status`, `kind`, `field` and `reason`.
After an error the session continues, and the next call works.

```r
tryCatch(cg_tc(-1), chemprops_error = function(e) cat(conditionMessage(e), "\n"))
```

Output:

```
invalid_input (status 257), input 'sum': must be finite and greater than 0 
```

## Measured inputs

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows this call in each language.


A function also takes an S3 object of class `"uncertain"` in place of a plain number. The caller
supplies the class, the accessors `nominal()` and `std_dev()`, the operators `-`, `*`, `+` and the
optional `covariance(x, y)`. The function name and the argument order do not change.
Plain calls do not change: the same types and the same result bits, and no measured-number package is loaded.

```r
plain <- lorentz_sigma(3.0, 5.0)         # plain call
measured <- lorentz_sigma(x, 5.0)        # x is an "uncertain" object; same call form
nominal(measured); std_dev(measured)
```

The nominal value has the same bits as the plain result. If one measured input is used in two
calls, the difference of the results has the combined `std_dev` of the shared derivative, not that
of two independent values. An error of the C library gives an error condition that names the input
or output. Near a corner or input limit the function gives its result and a `near_limit` warning.
The function list is in [uncertainty-scope.md](../docs/uncertainty-scope.md).

## Functions

Each function below lists its inputs with their units, and its result.
Temperatures, pressures and other units follow your numbers: the library does not convert.

### is_inchikey

**In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.

**Call:** `is_inchikey(key)`

**Inputs:** `key`: the text to check.

**Result:** True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists.

**It fails when:** It never fails. It gives false for a text of the wrong form.

### cg_omega

**In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.

**Call:** `cg_omega(sum)`

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The acentric factor. It has no unit.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### cg_pc

**In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.

**Call:** `cg_pc(sum)`

**Inputs:** `sum`: the group sum (finite).

**Result:** The critical pressure in Pa.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

### cg_tb

**In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.

**Call:** `cg_tb(sum)`

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The normal boiling point in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### cg_tc

**In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.

**Call:** `cg_tc(sum)`

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The critical temperature in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### cg_tm

**In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.

**Call:** `cg_tm(sum)`

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The melting point in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### cg_vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.

**Call:** `cg_vc(sum)`

**Inputs:** `sum`: the group sum (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

### costald_volume

**In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.

**Call:** `costald_volume(tc, v_star, omega, t)`

**Inputs:** `tc`: critical temperature in K (above 0). `v_star`: the characteristic volume in m³/mol (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0). The ratio `t / tc` must be from 0.25 to 0.95.

**Result:** The molar volume in m³/mol.

**It fails when:** An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type.

### rackett_volume

**In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.

**Call:** `rackett_volume(tc, pc, zra, t)`

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `zra`: the Rackett factor (above 0, no unit). `t`: temperature in K (above 0, not above `tc`).

**Result:** The molar volume in m³/mol.

**It fails when:** An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### rackett_volume_ref

**In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.

**Call:** `rackett_volume_ref(tc, zra, t_ref, v_ref, t)`

**Inputs:** `tc`: critical temperature in K (above 0). `zra`: the Rackett factor (above 0). `t_ref`: the known temperature in K (above 0, not above `tc`). `v_ref`: the volume at `t_ref` in m³/mol (above 0). `t`: new temperature in K (above 0, not above `tc`).

**Result:** The molar volume at `t` in m³/mol.

**It fails when:** An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type.

### dippr_100

**In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.

**Call:** `dippr_100(c, t)`

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### dippr_101

**In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.

**Call:** `dippr_101(c, t)`

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients. It is always above 0.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type.

### dippr_102

**In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.

**Call:** `dippr_102(c, t)`

**Inputs:** `c`: four coefficients `[A, B, C, D]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### dippr_104

**In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.

**Call:** `dippr_104(c, t)`

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### dippr_105

**In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.

**Call:** `dippr_105(c, t)`

**Inputs:** `c`: four coefficients `[A, B, C, D]` (finite; `B` and `C` above 0). `t`: temperature in K (above 0, not above `C`).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type.

### dippr_106

**In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.

**Call:** `dippr_106(c, tc, t)`

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `tc`: critical temperature in K (finite, above 0). `t`: temperature in K (above 0, not above `tc`).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### dippr_107

**In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.

**Call:** `dippr_107(c, t)`

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite; `C` and `E` above 0). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type.

### group_sum

**In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.

**Call:** `group_sum(counts, values)`

**Inputs:** `counts`: how many groups of each kind (finite, not below 0; fractions are allowed). `values`: the amount of each kind (finite; the same length as `counts`).

**Result:** The sum of each count times its amount. An empty list gives 0.

**It fails when:** A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type.

### joback_cp

**In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.

**Call:** `joback_cp(sums, t)`

**Inputs:** `sums`: four Joback group sums for the heat-capacity terms (finite). `t`: temperature in K (above 0).

**Result:** The heat capacity in J/(mol K).

**It fails when:** A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### joback_gf

**In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.

**Call:** `joback_gf(sum)`

**Inputs:** `sum`: the Joback group sum for Gibbs energy (finite).

**Result:** The Gibbs energy of formation in J/mol. It can be negative.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

### joback_hf

**In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.

**Call:** `joback_hf(sum)`

**Inputs:** `sum`: the Joback group sum for enthalpy of formation (finite).

**Result:** The enthalpy of formation in J/mol. It can be negative.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

### joback_hfus

**In plain words:** Estimates the heat that melts one mole of a solid at its melting point.

**Call:** `joback_hfus(sum)`

**Inputs:** `sum`: the Joback group sum for enthalpy of fusion (finite).

**Result:** The enthalpy of fusion in J/mol.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

### joback_hvap

**In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.

**Call:** `joback_hvap(sum)`

**Inputs:** `sum`: the Joback group sum for enthalpy of vaporization (finite).

**Result:** The enthalpy of vaporization in J/mol.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### joback_pc

**In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.

**Call:** `joback_pc(atoms, sum)`

**Inputs:** `atoms`: the number of atoms in the molecule (finite, above 0). `sum`: the Joback group sum for critical pressure (finite).

**Result:** The critical pressure in Pa.

**It fails when:** `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type.

### joback_tb

**In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.

**Call:** `joback_tb(sum)`

**Inputs:** `sum`: the Joback group sum for boiling point (finite).

**Result:** The normal boiling point in K.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### joback_tc

**In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.

**Call:** `joback_tc(tb, sum)`

**Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Joback group sum for critical temperature (finite).

**Result:** The critical temperature in K.

**It fails when:** `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type.

### joback_tm

**In plain words:** Estimates the melting point of a chemical from the groups in its molecule.

**Call:** `joback_tm(sum)`

**Inputs:** `sum`: the Joback group sum for melting point (finite).

**Result:** The melting point in K.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### joback_vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point.

**Call:** `joback_vc(sum)`

**Inputs:** `sum`: the Joback group sum for critical volume (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### joback_viscosity

**In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.

**Call:** `joback_viscosity(mw, sums, t)`

**Inputs:** `mw`: molar mass in g/mol (above 0). `sums`: two Joback group sums for viscosity (finite). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type.

### parse_record

**In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.

**Call:** `parse_record(line)`

**Inputs:** `line`: text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin`.

**Result:** A record, or nothing for an empty line or a line that starts with `#`.

**It fails when:** The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number.

### record_eval

**In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.

**Call:** `record_eval(record, t)`

**Inputs:** `record`: a record from `parse_record`. `t`: temperature in K (above 0, from `tmin` to `tmax` of the record).

**Result:** The property, in the unit of the coefficients of the record.

**It fails when:** `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails.

### lydersen_pc

**In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.

**Call:** `lydersen_pc(mw, sum)`

**Inputs:** `mw`: molar mass in g/mol (above 0). `sum`: the Lydersen group sum (finite).

**Result:** The critical pressure in Pa.

**It fails when:** An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type.

### lydersen_tc

**In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.

**Call:** `lydersen_tc(tb, sum)`

**Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Lydersen group sum (finite).

**Result:** The critical temperature in K.

**It fails when:** An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type.

### lydersen_vc

**In plain words:** Estimates the volume of one mole of a chemical at its critical point.

**Call:** `lydersen_vc(sum)`

**Inputs:** `sum`: the Lydersen group sum (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

### nasa7_cp_r

**In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.

**Call:** `nasa7_cp_r(a, t)`

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `cp / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### nasa7_h_rt

**In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.

**Call:** `nasa7_h_rt(a, t)`

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `h / (R t)`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### nasa7_s_r

**In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.

**Call:** `nasa7_s_r(a, t)`

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `s / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### nasa9_cp_r

**In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.

**Call:** `nasa9_cp_r(a, t)`

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `cp / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### nasa9_h_rt

**In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.

**Call:** `nasa9_h_rt(a, t)`

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `h / (R t)`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### nasa9_s_r

**In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.

**Call:** `nasa9_s_r(a, t)`

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `s / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### shomate_cp

**In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.

**Call:** `shomate_cp(c, t)`

**Inputs:** `c`: eight coefficients `[A, B, C, D, E, F, G, H]` (finite). `t`: temperature in K (above 0).

**Result:** The heat capacity in J/(mol K).

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### shomate_enthalpy

**In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.

**Call:** `shomate_enthalpy(c, t)`

**Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0).

**Result:** The enthalpy change from 298.15 K, in kJ/mol.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### shomate_entropy

**In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.

**Call:** `shomate_entropy(c, t)`

**Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0).

**Result:** The entropy in J/(mol K).

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### chapman_enskog_viscosity

**In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.

**Call:** `chapman_enskog_viscosity(mw, sigma, eps_k, t)`

**Inputs:** `mw`: molar mass in g/mol (above 0). `sigma`: molecule diameter in angstrom (above 0). `eps_k`: energy ratio ε/k in K (above 0). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

### eucken_conductivity

**In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.

**Call:** `eucken_conductivity(mw, cv, eta)`

**Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

### eucken_modified_conductivity

**In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.

**Call:** `eucken_modified_conductivity(mw, cv, eta)`

**Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

### letsou_stiel_viscosity

**In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.

**Call:** `letsou_stiel_viscosity(tc, pc, omega, mw, t)`

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method).

### sato_riedel_conductivity

**In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.

**Call:** `sato_riedel_conductivity(tc, tb, mw, t)`

**Inputs:** `tc`: critical temperature in K (above 0). `tb`: normal boiling point in K (above 0, below `tc`). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0, not above `tc`).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type.

### antoine_pressure

**In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.

**Call:** `antoine_pressure(a, b, c, t)`

**Inputs:** `a`, `b`, `c`: the Antoine numbers (finite; their unit follows your source). `t`: the temperature, in the unit of your numbers (finite, and `t + c` must be above 0).

**Result:** The vapor pressure, in the pressure unit of your numbers.

**It fails when:** An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type.

### antoine_temperature

**In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.

**Call:** `antoine_temperature(a, b, c, p)`

**Inputs:** `a`, `b`, `c`: the Antoine numbers (finite). `p`: the pressure, in the unit of your numbers (finite, above 0).

**Result:** The temperature, in the unit of your numbers.

**It fails when:** An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure.

### wagner_pressure

**In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.

**Call:** `wagner_pressure(coef, tc, pc, t)`

**Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`).

**Result:** The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### wagner36_pressure

**In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.

**Call:** `wagner36_pressure(coef, tc, pc, t)`

**Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`).

**Result:** The vapor pressure, in the unit of `pc`.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### acentric_factor

**In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.

**Call:** `acentric_factor(pc, psat)`

**Inputs:** `pc`: critical pressure (above 0). `psat`: vapor pressure at `t = 0.7 tc`, in the same unit as `pc` (above 0).

**Result:** The acentric factor. It has no unit.

**It fails when:** `pc` or `psat` is not finite or is 0 or less.

### ambrose_walton_pressure

**In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.

**Call:** `ambrose_walton_pressure(tc, pc, omega, t)`

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The vapor pressure in Pa.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### lee_kesler_acentric

**In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.

**Call:** `lee_kesler_acentric(tc, pc, tb)`

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The acentric factor. It has no unit.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type.

### lee_kesler_pressure

**In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.

**Call:** `lee_kesler_pressure(tc, pc, omega, t)`

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The vapor pressure in Pa.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### chen_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.

**Call:** `chen_enthalpy(tc, pc, tb)`

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The enthalpy of vaporization at `tb` in J/mol.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.

### pitzer_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.

**Call:** `pitzer_enthalpy(tc, omega, t)`

**Inputs:** `tc`: critical temperature in K (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The enthalpy of vaporization in J/mol.

**It fails when:** An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0.

### riedel_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.

**Call:** `riedel_enthalpy(tc, pc, tb)`

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The enthalpy of vaporization at `tb` in J/mol.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.

### watson_enthalpy

**In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.

**Call:** `watson_enthalpy(tc, t_ref, h_ref, n, t)`

**Inputs:** `tc`: critical temperature in K (above 0). `t_ref`: the known temperature in K (above 0, below `tc`). `h_ref`: the heat at `t_ref` in J/mol (above 0). `n`: the Watson exponent (above 0; 0.38 is common). `t`: new temperature in K (above 0, not above `tc`).

**Result:** The enthalpy of vaporization at `t`, in the unit of `h_ref`.

**It fails when:** An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0.

### wagner_temperature

**In plain words:** Gives the temperature at which the Wagner 2.5-5 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`.

**Call:** `wagner_temperature(coef, tc, pc, p, t_lo, t_hi)`

**Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `p`: the pressure, in the unit of `pc` (above 0). `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi <= tc`). Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### wagner36_temperature

**In plain words:** Gives the temperature at which the Wagner 3-6 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`.

**Call:** `wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)`

**Inputs:** `coef`: four Wagner numbers of a 3-6 fit `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `p`: the pressure, in the unit of `pc` (above 0). `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi <= tc`). Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### dippr_100_temperature

**In plain words:** Gives the temperature at which DIPPR form 100 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Call:** `dippr_100_temperature(c, y, t_lo, t_hi)`

**Inputs:** `c`: your 5 coefficients of the form (finite). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### dippr_101_temperature

**In plain words:** Gives the temperature at which DIPPR form 101 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Call:** `dippr_101_temperature(c, y, t_lo, t_hi)`

**Inputs:** `c`: your 5 coefficients of the form (finite). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### dippr_102_temperature

**In plain words:** Gives the temperature at which DIPPR form 102 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Call:** `dippr_102_temperature(c, y, t_lo, t_hi)`

**Inputs:** `c`: your 4 coefficients of the form (finite). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### dippr_104_temperature

**In plain words:** Gives the temperature at which DIPPR form 104 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Call:** `dippr_104_temperature(c, y, t_lo, t_hi)`

**Inputs:** `c`: your 5 coefficients of the form (finite). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### dippr_105_temperature

**In plain words:** Gives the temperature at which DIPPR form 105 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Call:** `dippr_105_temperature(c, y, t_lo, t_hi)`

**Inputs:** `c`: your 4 coefficients of the form (finite). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### dippr_106_temperature

**In plain words:** Gives the temperature at which DIPPR form 106 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Call:** `dippr_106_temperature(c, tc, y, t_lo, t_hi)`

**Inputs:** `c`: your 5 coefficients of the form (finite). `tc`: the critical temperature in K (`t_hi <= tc`). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### dippr_107_temperature

**In plain words:** Gives the temperature at which DIPPR form 107 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`.

**Call:** `dippr_107_temperature(c, y, t_lo, t_hi)`

**Inputs:** `c`: your 5 coefficients of the form (finite). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The temperature in K.

**It fails when:** An input is not valid (the error names it), the form is not strictly monotone on the range, or the value is outside what the form takes on the range.

### kay_tc

**In plain words:** The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components.

**Call:** `kay_tc(x, tc)`

**Inputs:** `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc`: critical temperature in K, one value for each component, in the order of `x`. Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The mixture critical temperature in K.

**It fails when:** `x` is empty, differs in length from `tc`, does not sum to 1, or an entry is not valid.

### kay_pc

**In plain words:** The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components.

**Call:** `kay_pc(x, pc)`

**Inputs:** `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `pc`: critical pressure, one value for each component, in the order of `x`. Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The mixture critical pressure in the unit of `pc`.

**It fails when:** `x` is empty, differs in length from `pc`, does not sum to 1, or an entry is not valid.

### kay_omega

**In plain words:** The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components.

**Call:** `kay_omega(x, omega)`

**Inputs:** `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `omega`: acentric factor, one value for each component, in the order of `x`. Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** The mixture acentric factor.

**It fails when:** `x` is empty, differs in length from `omega`, does not sum to 1, or an entry is not valid.

### lorentz_sigma

**In plain words:** The collision diameter of an unlike pair: the mean of the two diameters.

**Call:** `lorentz_sigma(sigma_i, sigma_j)`

**Inputs:** `sigma_i`, `sigma_j`: diameters above 0. Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** `(sigma_i + sigma_j) / 2`.

**It fails when:** A diameter is not finite or not above 0.

### berthelot_epsilon

**In plain words:** The energy parameter of an unlike pair, with an interaction parameter that you choose.

**Call:** `berthelot_epsilon(eps_i, eps_j, k_ij)`

**Inputs:** `eps_i`, `eps_j`: energies at least 0. `k_ij`: finite and below 1 (0 gives the plain geometric mean). Each input is a plain number. `coef`, `c`, `x` and the lists of values are numeric vectors; a wrong length is an error.

**Result:** `(1 - k_ij) * sqrt(eps_i * eps_j)`.

**It fails when:** An input is not valid.

Example of the inverse functions. The numbers are invented. The form 100 is `2 + 0.5 * t`, so the value 152 is at 300 K. The unlike pair energy of 4 and 9 with `k_ij = 0` is the geometric mean, 6.

```r
library(ricemathchemprops)
print(dippr_100_temperature(c(2, 0.5, 0, 0, 0), 152, 200, 450))
print(berthelot_epsilon(4, 9, 0))
```

Output:

```
[1] 300
[1] 6
```

Not in this language: batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch, cg_omega_propagate, cg_omega_u, cg_pc_propagate, cg_pc_u, cg_tb_propagate, cg_tb_u, cg_tc_propagate, cg_tc_u, cg_tm_propagate, cg_tm_u, cg_vc_propagate, cg_vc_u, costald_volume_propagate, costald_volume_u, rackett_volume_propagate, rackett_volume_ref_propagate, rackett_volume_ref_u, rackett_volume_u, joback_gf_propagate, joback_gf_u, joback_hf_propagate, joback_hf_u, joback_hfus_propagate, joback_hfus_u, joback_hvap_propagate, joback_hvap_u, joback_pc_propagate, joback_pc_u, joback_tb_propagate, joback_tb_u, joback_tc_propagate, joback_tc_u, joback_tm_propagate, joback_tm_u, joback_vc_propagate, joback_vc_u, record_eval_propagate, record_eval_u, lydersen_pc_propagate, lydersen_pc_u, lydersen_tc_propagate, lydersen_tc_u, lydersen_vc_propagate, lydersen_vc_u, chapman_enskog_viscosity_propagate, chapman_enskog_viscosity_u, eucken_conductivity_propagate, eucken_conductivity_u, eucken_modified_conductivity_propagate, eucken_modified_conductivity_u, letsou_stiel_viscosity_propagate, letsou_stiel_viscosity_u, sato_riedel_conductivity_propagate, sato_riedel_conductivity_u, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature_propagate, antoine_temperature_u, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure_propagate, lee_kesler_pressure_u, chen_enthalpy_propagate, chen_enthalpy_u, pitzer_enthalpy_propagate, pitzer_enthalpy_u, riedel_enthalpy_propagate, riedel_enthalpy_u, watson_enthalpy_propagate, watson_enthalpy_u (the batch functions of the Rust crate, and the `_u` and `_propagate` forms: pass an `"uncertain"` object to the plain name instead)., lorentz_sigma_u, lorentz_sigma_propagate, berthelot_epsilon_u, berthelot_epsilon_propagate

## Release notes

The R package is new on this page. The gate now builds it and runs its tests.

## Help

Report a fault at https://github.com/ricemath/ricemath-chem-props/issues.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
