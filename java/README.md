# chemprops, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-chem-props/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-chem-props/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-chem-props/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-chem-props/blob/main/vb/README.md)

## What the library does

chemprops works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
You bring the numbers of your chemical. The library does the maths and gives you the answer.
This Java package calls the same C library as the other languages, so the answers are the same.
It uses the Foreign Function and Memory API of Java. It needs Java 22 or later. It has no other package.

## Install

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-chem-props</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-chem-props:0.1.2'
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-chem-props-capi`. The file is then in `target/release/`. Its name is `libricemath_chem_props_capi.so` (on macOS `libricemath_chem_props_capi.dylib`, on Windows `ricemath_chem_props_capi.dll`).
2. Compile the package: `javac --release 22 -d classes $(find java/src/main/java -name '*.java')`.
3. Make the jar: `jar --create --file ricemath-chem-props.jar -C classes .`
4. Tell Java where the library file is. The package looks in this order:
   the system property `ricemath.chem-props.lib` (the full path of the file, for example `-Dricemath.chem-props.lib=/path/to/libricemath_chem_props_capi.so`),
   the environment variable `RICEMATH_CHEM_PROPS_LIB` (the full path of the file),
   a library packed in the jar, and then the system library path.
5. Start Java with `--enable-native-access=ALL-UNNAMED` and the jar on the class path.

When no way works, the error message names the property `ricemath.chem-props.lib` and the file name that it looks for.

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-chem-props</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-chem-props:0.1.2'
```

The jar from Maven Central holds the C library for each platform (`native/<os>-<arch>/`): linux-x86_64, linux-aarch64, macos-x86_64, macos-aarch64, windows-x86_64.
The loader writes the file for your platform to a private temporary folder, loads it, and removes it at the end.
On another platform the error names the platform and the property `ricemath.chem-props.lib`.
Start Java with `--enable-native-access=ALL-UNNAMED`.

## Example

This program is `java/src/test/java/Example.java`.

```java
import com.ricemath.chemprops.ChemProps;
import com.ricemath.chemprops.ChempropsException;

/** The example of java/README.md. */
public final class Example {
  private Example() {}

  public static void main(String[] args) {
    double pressure = ChemProps.antoinePressure(4.0, 1200.0, -50.0, 300.0);
    System.out.println("vapor pressure: " + pressure);
    try {
      ChemProps.antoinePressure(4.0, 1200.0, -50.0, Double.NaN);
    } catch (ChempropsException e) {
      System.out.println("error kind: " + e.kind());
      System.out.println("error field: " + e.field());
      System.out.println("error reason: " + e.reason());
    }
  }
}
```

Run it with the library file named:

```
java --enable-native-access=ALL-UNNAMED -Dricemath.chem-props.lib=target/release/libricemath_chem_props_capi.so -cp classes:test-classes Example
```

It prints:

```
vapor pressure: 0.15848931924611143
error kind: INVALID_INPUT
error field: t
error reason: must be finite
```

## Uncertainty

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows this call in each language.

The plain call above does not change. A call with `Measured` arguments has the same method name and gives
a `Propagated` result with the value, the standard deviation, the gradient and the warnings. Plain calls
with `double` or `float` arguments compile without a cast and give the same bits as before.

This program is `java/src/test/java/UncertainExample.java`.

```java
import com.ricemath.chemprops.ChemProps;
import com.ricemath.chemprops.Measured;
import com.ricemath.chemprops.Propagated;

/** The uncertainty example of java/README.md. */
public final class UncertainExample {
  private UncertainExample() {}

  public static void main(String[] args) {
    double plain = ChemProps.antoinePressure(4.0, 1200.0, -50.0, 300.0);
    Propagated measured =
        ChemProps.antoinePressure(
            Measured.exact(4.0), Measured.exact(1200.0), Measured.exact(-50.0), new Measured(300.0, 0.5));
    System.out.println("same nominal bits: " + (Double.doubleToRawLongBits(plain) == Double.doubleToRawLongBits(measured.value())));
    System.out.println("has standard deviation: " + (measured.stdDev() > 0.0));
  }
}
```

Side by side:

| Plain call | Measured call |
| --- | --- |
| `double p = ChemProps.antoinePressure(4.0, 1200.0, -50.0, 300.0);` | `Propagated p = ChemProps.antoinePressure(Measured.exact(4.0), Measured.exact(1200.0), Measured.exact(-50.0), new Measured(300.0, 0.5));` |

It prints:

```
same nominal bits: true
has standard deviation: true
```

## How to read an error

A method that the C library rejects throws `ChempropsException`. It is an unchecked exception.
`kind()` is an enum: `INVALID_INPUT` (an input is not valid), `NO_VALUE` (the inputs are valid, but the result does not exist), `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`field()` is the name of the input that failed, `reason()` is a short text, and `position()` counts the inputs from 0.
`expected()`, `found()` and `index()` hold a number when the library gives one. `expectedValue()` and `foundValue()` do the same for real numbers.
The program goes on after the exception. The library gives no status code as a number.
An array of the wrong length throws `IllegalArgumentException` before the C library is called.

## Types

- `double` is the f64 form. A method with `float` arguments is the f32 form of the same function.
- A slice is a `double[]` or a `float[]`. A method that needs a fixed count (for example 5 coefficients) checks it.
- `parseRecord` gives an `Optional<ChempropsRecord>`. It is empty for an empty line or a line that starts with `#`.
- No function of this library takes a callback.
- Each call uses its own memory and keeps nothing after it. All methods are safe to call from more than one thread.
- The names of the inputs below are lowerCamelCase in Java: `eps_k` is `epsK`, `t_ref` is `tRef`.

## Functions without a Java method

- `rm_chemprops_error_kind`: it splits a numeric status code, and Java never gives out a status code. The exception holds the kind.
- `rm_chemprops_error_kind_name`: it names a numeric status code. Use `ChempropsException.Kind` instead.
- `rm_chemprops_is_inchikey_f32`: it gives the same answer as `isInchikey` and has no float input, so it has no overload.
- `rm_chemprops_parse_record_f32`: it gives the same answer as `parseRecord` and has no float input, so it has no overload.

Not in this language: note_text, record_eval_propagate, record_eval_u, eucken_conductivity_propagate, eucken_conductivity_u, eucken_modified_conductivity_propagate, eucken_modified_conductivity_u, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature_propagate, antoine_temperature_u, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure_propagate, lee_kesler_pressure_u, chen_enthalpy_propagate, chen_enthalpy_u, pitzer_enthalpy_propagate, pitzer_enthalpy_u, riedel_enthalpy_propagate, riedel_enthalpy_u, watson_enthalpy_propagate, watson_enthalpy_u, joback_vc_u, joback_vc_propagate, joback_hf_u, joback_hf_propagate, joback_gf_u, joback_gf_propagate, joback_hvap_u, joback_hvap_propagate, joback_hfus_u, joback_hfus_propagate, lydersen_tc_u, lydersen_tc_propagate, lydersen_pc_u, lydersen_pc_propagate, lydersen_vc_u, lydersen_vc_propagate, lorentz_sigma_u, lorentz_sigma_propagate, berthelot_epsilon_u, berthelot_epsilon_propagate, letsou_stiel_viscosity_u, letsou_stiel_viscosity_propagate, chapman_enskog_viscosity_u, chapman_enskog_viscosity_propagate, sato_riedel_conductivity_u, sato_riedel_conductivity_propagate, cg_tc_u, cg_tc_propagate, cg_pc_u, cg_pc_propagate, cg_vc_u, cg_vc_propagate, cg_tb_u, cg_tb_propagate, cg_tm_u, cg_tm_propagate, cg_omega_u, cg_omega_propagate, rackett_volume_u, rackett_volume_propagate, rackett_volume_ref_u, rackett_volume_ref_propagate, costald_volume_u, costald_volume_propagate, joback_tb_u, joback_tb_propagate, joback_tm_u, joback_tm_propagate, joback_tc_u, joback_tc_propagate, joback_pc_u, joback_pc_propagate, batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch (the batch functions of the Rust crate)..

## Functions

`version()` gives the version text of the C library.

### isInchikey

`static boolean isInchikey(String key)`

**In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.

**Inputs:** `key`: the text to check.

**Result:** True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists.

**It fails when:** It never fails. It gives false for a text of the wrong form.

### cgTc

`static double cgTc(double sum)`

**In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The critical temperature in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### cgPc

`static double cgPc(double sum)`

**In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite).

**Result:** The critical pressure in Pa.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

### cgVc

`static double cgVc(double sum)`

**In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

### cgTb

`static double cgTb(double sum)`

**In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The normal boiling point in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### cgTm

`static double cgTm(double sum)`

**In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The melting point in K.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### cgOmega

`static double cgOmega(double sum)`

**In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.

**Inputs:** `sum`: the group sum (finite, above 0).

**Result:** The acentric factor. It has no unit.

**It fails when:** `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.

### rackettVolume

`static double rackettVolume(double tc, double pc, double zra, double t)`

**In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `zra`: the Rackett factor (above 0, no unit). `t`: temperature in K (above 0, not above `tc`).

**Result:** The molar volume in m³/mol.

**It fails when:** An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### rackettVolumeRef

`static double rackettVolumeRef(double tc, double zra, double tRef, double vRef, double t)`

**In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.

**Inputs:** `tc`: critical temperature in K (above 0). `zra`: the Rackett factor (above 0). `t_ref`: the known temperature in K (above 0, not above `tc`). `v_ref`: the volume at `t_ref` in m³/mol (above 0). `t`: new temperature in K (above 0, not above `tc`).

**Result:** The molar volume at `t` in m³/mol.

**It fails when:** An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type.

### costaldVolume

`static double costaldVolume(double tc, double vStar, double omega, double t)`

**In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.

**Inputs:** `tc`: critical temperature in K (above 0). `v_star`: the characteristic volume in m³/mol (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0). The ratio `t / tc` must be from 0.25 to 0.95.

**Result:** The molar volume in m³/mol.

**It fails when:** An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type.

### dippr100

`static double dippr100(double[] c, double t)`

**In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### dippr101

`static double dippr101(double[] c, double t)`

**In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients. It is always above 0.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type.

### dippr102

`static double dippr102(double[] c, double t)`

**In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.

**Inputs:** `c`: four coefficients `[A, B, C, D]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### dippr104

`static double dippr104(double[] c, double t)`

**In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### dippr105

`static double dippr105(double[] c, double t)`

**In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.

**Inputs:** `c`: four coefficients `[A, B, C, D]` (finite; `B` and `C` above 0). `t`: temperature in K (above 0, not above `C`).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type.

### dippr106

`static double dippr106(double[] c, double tc, double t)`

**In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite). `tc`: critical temperature in K (finite, above 0). `t`: temperature in K (above 0, not above `tc`).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### dippr107

`static double dippr107(double[] c, double t)`

**In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.

**Inputs:** `c`: five coefficients `[A, B, C, D, E]` (finite; `C` and `E` above 0). `t`: temperature in K (above 0).

**Result:** The property, in the unit of your coefficients.

**It fails when:** A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type.

### groupSum

`static double groupSum(double[] counts, double[] values)`

**In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.

**Inputs:** `counts`: how many groups of each kind (finite, not below 0; fractions are allowed). `values`: the amount of each kind (finite; the same length as `counts`).

**Result:** The sum of each count times its amount. An empty list gives 0.

**It fails when:** A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type.

### jobackTb

`static double jobackTb(double sum)`

**In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.

**Inputs:** `sum`: the Joback group sum for boiling point (finite).

**Result:** The normal boiling point in K.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### jobackTm

`static double jobackTm(double sum)`

**In plain words:** Estimates the melting point of a chemical from the groups in its molecule.

**Inputs:** `sum`: the Joback group sum for melting point (finite).

**Result:** The melting point in K.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### jobackTc

`static double jobackTc(double tb, double sum)`

**In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.

**Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Joback group sum for critical temperature (finite).

**Result:** The critical temperature in K.

**It fails when:** `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type.

### jobackPc

`static double jobackPc(double atoms, double sum)`

**In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.

**Inputs:** `atoms`: the number of atoms in the molecule (finite, above 0). `sum`: the Joback group sum for critical pressure (finite).

**Result:** The critical pressure in Pa.

**It fails when:** `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type.

### jobackVc

`static double jobackVc(double sum)`

**In plain words:** Estimates the volume of one mole of a chemical at its critical point.

**Inputs:** `sum`: the Joback group sum for critical volume (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### jobackHf

`static double jobackHf(double sum)`

**In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.

**Inputs:** `sum`: the Joback group sum for enthalpy of formation (finite).

**Result:** The enthalpy of formation in J/mol. It can be negative.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

### jobackGf

`static double jobackGf(double sum)`

**In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.

**Inputs:** `sum`: the Joback group sum for Gibbs energy (finite).

**Result:** The Gibbs energy of formation in J/mol. It can be negative.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

### jobackHvap

`static double jobackHvap(double sum)`

**In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.

**Inputs:** `sum`: the Joback group sum for enthalpy of vaporization (finite).

**Result:** The enthalpy of vaporization in J/mol.

**It fails when:** `sum` is not finite, or the result is below 0 or does not fit in the number type.

### jobackHfus

`static double jobackHfus(double sum)`

**In plain words:** Estimates the heat that melts one mole of a solid at its melting point.

**Inputs:** `sum`: the Joback group sum for enthalpy of fusion (finite).

**Result:** The enthalpy of fusion in J/mol.

**It fails when:** `sum` is not finite, or the result does not fit in the number type.

### jobackCp

`static double jobackCp(double[] sums, double t)`

**In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.

**Inputs:** `sums`: four Joback group sums for the heat-capacity terms (finite). `t`: temperature in K (above 0).

**Result:** The heat capacity in J/(mol K).

**It fails when:** A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### jobackViscosity

`static double jobackViscosity(double mw, double[] sums, double t)`

**In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.

**Inputs:** `mw`: molar mass in g/mol (above 0). `sums`: two Joback group sums for viscosity (finite). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type.

### lydersenTc

`static double lydersenTc(double tb, double sum)`

**In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.

**Inputs:** `tb`: normal boiling point in K (above 0). `sum`: the Lydersen group sum (finite).

**Result:** The critical temperature in K.

**It fails when:** An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type.

### lydersenPc

`static double lydersenPc(double mw, double sum)`

**In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.

**Inputs:** `mw`: molar mass in g/mol (above 0). `sum`: the Lydersen group sum (finite).

**Result:** The critical pressure in Pa.

**It fails when:** An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type.

### lydersenVc

`static double lydersenVc(double sum)`

**In plain words:** Estimates the volume of one mole of a chemical at its critical point.

**Inputs:** `sum`: the Lydersen group sum (finite).

**Result:** The critical volume in m³/mol.

**It fails when:** `sum` is not finite, or the result is 0 or less or does not fit in the number type.

### nasa7CpR

`static double nasa7CpR(double[] a, double t)`

**In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `cp / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### nasa7HRt

`static double nasa7HRt(double[] a, double t)`

**In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `h / (R t)`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### nasa7SR

`static double nasa7SR(double[] a, double t)`

**In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.

**Inputs:** `a`: seven coefficients (finite). `t`: temperature in K (above 0).

**Result:** `s / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### nasa9CpR

`static double nasa9CpR(double[] a, double t)`

**In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `cp / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### nasa9HRt

`static double nasa9HRt(double[] a, double t)`

**In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `h / (R t)`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### nasa9SR

`static double nasa9SR(double[] a, double t)`

**In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.

**Inputs:** `a`: nine coefficients (finite). `t`: temperature in K (above 0).

**Result:** `s / R`. It has no unit.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### shomateCp

`static double shomateCp(double[] c, double t)`

**In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.

**Inputs:** `c`: eight coefficients `[A, B, C, D, E, F, G, H]` (finite). `t`: temperature in K (above 0).

**Result:** The heat capacity in J/(mol K).

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### shomateEnthalpy

`static double shomateEnthalpy(double[] c, double t)`

**In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.

**Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0).

**Result:** The enthalpy change from 298.15 K, in kJ/mol.

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### shomateEntropy

`static double shomateEntropy(double[] c, double t)`

**In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.

**Inputs:** `c`: eight coefficients (finite). `t`: temperature in K (above 0).

**Result:** The entropy in J/(mol K).

**It fails when:** A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.

### letsouStielViscosity

`static double letsouStielViscosity(double tc, double pc, double omega, double mw, double t)`

**In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method).

### chapmanEnskogViscosity

`static double chapmanEnskogViscosity(double mw, double sigma, double epsK, double t)`

**In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.

**Inputs:** `mw`: molar mass in g/mol (above 0). `sigma`: molecule diameter in angstrom (above 0). `eps_k`: energy ratio ε/k in K (above 0). `t`: temperature in K (above 0).

**Result:** The viscosity in Pa s.

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

### satoRiedelConductivity

`static double satoRiedelConductivity(double tc, double tb, double mw, double t)`

**In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.

**Inputs:** `tc`: critical temperature in K (above 0). `tb`: normal boiling point in K (above 0, below `tc`). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0, not above `tc`).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type.

### euckenConductivity

`static double euckenConductivity(double mw, double cv, double eta)`

**In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.

**Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

### euckenModifiedConductivity

`static double euckenModifiedConductivity(double mw, double cv, double eta)`

**In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.

**Inputs:** `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0).

**Result:** The thermal conductivity in W/(m K).

**It fails when:** An input is not finite, an input is 0 or less, or the result does not fit in the number type.

### antoinePressure

`static double antoinePressure(double a, double b, double c, double t)`

**In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.

**Inputs:** `a`, `b`, `c`: the Antoine numbers (finite; their unit follows your source). `t`: the temperature, in the unit of your numbers (finite, and `t + c` must be above 0).

**Result:** The vapor pressure, in the pressure unit of your numbers.

**It fails when:** An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type.

### antoineTemperature

`static double antoineTemperature(double a, double b, double c, double p)`

**In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.

**Inputs:** `a`, `b`, `c`: the Antoine numbers (finite). `p`: the pressure, in the unit of your numbers (finite, above 0).

**Result:** The temperature, in the unit of your numbers.

**It fails when:** An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure.

### wagnerPressure

`static double wagnerPressure(double[] coef, double tc, double pc, double t)`

**In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.

**Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`).

**Result:** The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### wagner36Pressure

`static double wagner36Pressure(double[] coef, double tc, double pc, double t)`

**In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.

**Inputs:** `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`).

**Result:** The vapor pressure, in the unit of `pc`.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### leeKeslerPressure

`static double leeKeslerPressure(double tc, double pc, double omega, double t)`

**In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The vapor pressure in Pa.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### ambroseWaltonPressure

`static double ambroseWaltonPressure(double tc, double pc, double omega, double t)`

**In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The vapor pressure in Pa.

**It fails when:** An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.

### acentricFactor

`static double acentricFactor(double pc, double psat)`

**In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.

**Inputs:** `pc`: critical pressure (above 0). `psat`: vapor pressure at `t = 0.7 tc`, in the same unit as `pc` (above 0).

**Result:** The acentric factor. It has no unit.

**It fails when:** `pc` or `psat` is not finite or is 0 or less.

### leeKeslerAcentric

`static double leeKeslerAcentric(double tc, double pc, double tb)`

**In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The acentric factor. It has no unit.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type.

### watsonEnthalpy

`static double watsonEnthalpy(double tc, double tRef, double hRef, double n, double t)`

**In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.

**Inputs:** `tc`: critical temperature in K (above 0). `t_ref`: the known temperature in K (above 0, below `tc`). `h_ref`: the heat at `t_ref` in J/mol (above 0). `n`: the Watson exponent (above 0; 0.38 is common). `t`: new temperature in K (above 0, not above `tc`).

**Result:** The enthalpy of vaporization at `t`, in the unit of `h_ref`.

**It fails when:** An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0.

### pitzerEnthalpy

`static double pitzerEnthalpy(double tc, double omega, double t)`

**In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.

**Inputs:** `tc`: critical temperature in K (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`).

**Result:** The enthalpy of vaporization in J/mol.

**It fails when:** An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0.

### riedelEnthalpy

`static double riedelEnthalpy(double tc, double pc, double tb)`

**In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The enthalpy of vaporization at `tb` in J/mol.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.

### chenEnthalpy

`static double chenEnthalpy(double tc, double pc, double tb)`

**In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.

**Inputs:** `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`).

**Result:** The enthalpy of vaporization at `tb` in J/mol.

**It fails when:** An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.

### parseRecord

`static Optional<ChempropsRecord> parseRecord(String line)`

**In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.

**Inputs:** `line`: text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin`.

**Result:** A record, or nothing for an empty line or a line that starts with `#`.

**It fails when:** The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number.

### recordEval

`static double recordEval(ChempropsRecord record, double t)`

**In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.

**Inputs:** `record`: a record from `parse_record`. `t`: temperature in K (above 0, from `tmin` to `tmax` of the record).

**Result:** The property, in the unit of the coefficients of the record.

**It fails when:** `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails.

### wagnerTemperature

`ChemProps.wagnerTemperature(new double[] {-7.8, 1.6, -2.1, -2.9}, 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested vapor pressure.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
**Result:** Temperature in K.
**Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.wagnerTemperature(new double[] {-7.8, 1.6, -2.1, -2.9}, 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0));
```

```text
250.000000
```

**Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The float overload takes the same inputs as float values and arrays.

### wagner36Temperature

`ChemProps.wagner36Temperature(new double[] {-7.8, 1.6, -2.1, -2.9}, 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested vapor pressure.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
**Result:** Temperature in K.
**Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.wagner36Temperature(new double[] {-7.8, 1.6, -2.1, -2.9}, 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0));
```

```text
250.000000
```

**Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The float overload takes the same inputs as float values and arrays.

### dippr100Temperature

`ChemProps.dippr100Temperature(new double[] {2.0, 0.5, 0.0, 0.0, 0.0}, 127.0, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
**Result:** Temperature in K.
**Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.dippr100Temperature(new double[] {2.0, 0.5, 0.0, 0.0, 0.0}, 127.0, 200.0, 450.0));
```

```text
250.000000
```

**Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The float overload takes the same inputs as float values and arrays.

### dippr101Temperature

`ChemProps.dippr101Temperature(new double[] {1.0, -100.0, 0.0, 0.0, 0.0}, 1.8221188003905089, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
**Result:** Temperature in K.
**Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.dippr101Temperature(new double[] {1.0, -100.0, 0.0, 0.0, 0.0}, 1.8221188003905089, 200.0, 450.0));
```

```text
250.000000
```

**Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The float overload takes the same inputs as float values and arrays.

### dippr102Temperature

`ChemProps.dippr102Temperature(new double[] {1.0, 1.0, 0.0, 0.0}, 250.0, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
**Result:** Temperature in K.
**Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.dippr102Temperature(new double[] {1.0, 1.0, 0.0, 0.0}, 250.0, 200.0, 450.0));
```

```text
250.000000
```

**Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The float overload takes the same inputs as float values and arrays.

### dippr104Temperature

`ChemProps.dippr104Temperature(new double[] {1.0, 100.0, 0.0, 0.0, 0.0}, 1.4, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
**Result:** Temperature in K.
**Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.dippr104Temperature(new double[] {1.0, 100.0, 0.0, 0.0, 0.0}, 1.4, 200.0, 450.0));
```

```text
250.000000
```

**Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The float overload takes the same inputs as float values and arrays.

### dippr105Temperature

`ChemProps.dippr105Temperature(new double[] {1.0, 0.25, 600.0, 0.3}, 13.008606632701007, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
**Result:** Temperature in K.
**Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.dippr105Temperature(new double[] {1.0, 0.25, 600.0, 0.3}, 13.008606632701007, 200.0, 450.0));
```

```text
250.000000
```

**Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The float overload takes the same inputs as float values and arrays.

### dippr106Temperature

`ChemProps.dippr106Temperature(new double[] {0.5, 0.3, 0.0, 0.0, 0.0}, 600.0, 0.4253486341099755, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
**Result:** Temperature in K.
**Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.dippr106Temperature(new double[] {0.5, 0.3, 0.0, 0.0, 0.0}, 600.0, 0.4253486341099755, 200.0, 450.0));
```

```text
250.000000
```

**Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The float overload takes the same inputs as float values and arrays.

### dippr107Temperature

`ChemProps.dippr107Temperature(new double[] {1.0, 100.0, 500.0, 0.0, 300.0}, 31.408731935228438, 200.0, 450.0)`

**In plain words:** Finds the temperature that gives the requested DIPPR property value.
**Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc.
**Result:** Temperature in K.
**Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.dippr107Temperature(new double[] {1.0, 100.0, 500.0, 0.0, 300.0}, 31.408731935228438, 200.0, 450.0));
```

```text
250.000000
```

**Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The float overload takes the same inputs as float values and arrays.

### kayTc

`ChemProps.kayTc(new double[] {0.25, 0.75}, new double[] {400.0, 520.0})`

**In plain words:** Combines component values with mole fractions.
**Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative.
**Result:** Critical temperature in K.
**Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.kayTc(new double[] {0.25, 0.75}, new double[] {400.0, 520.0}));
```

```text
490.000000
```

**Method:** The core applies the Kay weighted sum. The float overload takes the same inputs as float values and arrays.

### kayPc

`ChemProps.kayPc(new double[] {0.25, 0.75}, new double[] {4000000.0, 3100000.0})`

**In plain words:** Combines component values with mole fractions.
**Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative.
**Result:** Critical pressure in the units of pc.
**Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.kayPc(new double[] {0.25, 0.75}, new double[] {4000000.0, 3100000.0}));
```

```text
3325000.000000
```

**Method:** The core applies the Kay weighted sum. The float overload takes the same inputs as float values and arrays.

### kayOmega

`ChemProps.kayOmega(new double[] {0.25, 0.75}, new double[] {0.1, 0.3})`

**In plain words:** Combines component values with mole fractions.
**Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative.
**Result:** Dimensionless acentric factor.
**Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.kayOmega(new double[] {0.25, 0.75}, new double[] {0.1, 0.3}));
```

```text
0.250000
```

**Method:** The core applies the Kay weighted sum. The float overload takes the same inputs as float values and arrays.

### lorentzSigma

`ChemProps.lorentzSigma(3.0, 4.0)`

**In plain words:** Combines the two component sizes.
**Inputs:** Two positive finite sizes in one unit.
**Result:** Size in the units of sigma_i and sigma_j.
**Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.lorentzSigma(3.0, 4.0));
```

```text
3.500000
```

**Method:** The core applies the Lorentz arithmetic mean. The float overload takes the same inputs as float values and arrays.

### berthelotEpsilon

`ChemProps.berthelotEpsilon(100.0, 400.0, 0.0)`

**In plain words:** Combines the two component energies with an interaction correction.
**Inputs:** Positive finite energies in one unit; finite dimensionless k_ij < 1.
**Result:** Energy in the units of eps_i and eps_j.
**Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. Throws `ChempropsException`; a wrong fixed array length throws `IllegalArgumentException`.
**Example:**

```java
System.out.printf(java.util.Locale.ROOT, "%.6f%n", ChemProps.berthelotEpsilon(100.0, 400.0, 0.0));
```

```text
200.000000
```

**Method:** The core applies the Berthelot geometric mean and interaction factor. The float overload takes the same inputs as float values and arrays.

## Release notes

- 0.1.2: first release of the Java package. It has a method for every function of the C library, except those named above.

More: [https://github.com/ricemath/ricemath-chem-props/tree/main/java](https://github.com/ricemath/ricemath-chem-props/tree/main/java)

## Measured values and propagation

`Measured(value, stdDev)` and `Measured.exact(x)` hold an input with its standard deviation; an invalid
`stdDev` throws `ChempropsException` with field `std_dev`. Each `ChemProps.<function>Propagate(x, u, r)`
calls the C function `rm_chemprops_<function>_propagate` with the values `x`, the standard deviations `u`
and a row-major correlation matrix `r` (`null` for independent inputs). The result `Propagated` has
`value()`, `stdDev()`, `gradient()`, `warnings()` and `isAvailable()`; reading `value()` of an
unavailable output throws `ChempropsException` of kind `NO_VALUE`. A `near_limit` warning is also
logged once at level WARNING by the `System.Logger` named `com.ricemath.chemprops`.

## Technical notes

The Java methods call the C library through the Foreign Function and Memory API.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
