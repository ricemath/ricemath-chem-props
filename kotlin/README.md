# chemprops, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-chem-props/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-chem-props/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-chem-props/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-chem-props/blob/main/vb/README.md)

## What the library does

chemprops works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
You bring the numbers of your chemical. The library does the maths and gives you the answer.
This Kotlin package is a thin layer over the Java package of this library. It adds named arguments, default arguments and Kotlin types (`Double`, `Float`, `DoubleArray`, `FloatArray`). It does no maths of its own.
It works on the desktop and server JVM with Java 22 or later. It does not work on Android.

## Install

The package is not on a package index. Build it from the source folder with `javac` and `kotlinc`:

1. Build the C library: `cargo build --release -p ricemath-chem-props-capi`. The file is then in `target/release/`. Its name is `libricemath_chem_props_capi.so` (on macOS `libricemath_chem_props_capi.dylib`, on Windows `ricemath_chem_props_capi.dll`).
2. Compile the Java classes: `javac --release 22 -d classes $(find java/src/main/java -name '*.java')`.
3. Compile the Kotlin layer: `kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin/com/ricemath/chemprops/kotlin/*.kt`.
4. Start Java with `--enable-native-access=ALL-UNNAMED`, the folder `classes` and the Kotlin standard library on the class path, and the library file named: `-Dricemath.chem-props.lib=/path/to/libricemath_chem_props_capi.so`.

## Example

This program is `kotlin/src/test/kotlin/Example.kt`.

```kotlin
import com.ricemath.chemprops.ChempropsException
import com.ricemath.chemprops.Measured
import com.ricemath.chemprops.kotlin.antoinePressure

fun main() {
    val pressure = antoinePressure(a = 4.0, b = 1200.0, c = -50.0, t = 300.0)
    println("vapor pressure: $pressure")
    val measured =
        antoinePressure(Measured.exact(4.0), Measured.exact(1200.0), Measured.exact(-50.0), Measured(300.0, 0.5))
    println("same value: ${measured.value() == pressure}")
    println("has standard deviation: ${measured.stdDev() > 0.0}")
    try {
        antoinePressure(a = 4.0, b = 1200.0, c = -50.0, t = Double.NaN)
    } catch (e: ChempropsException) {
        println("error kind: ${e.kind()}")
        println("error field: ${e.field()}")
        println("error reason: ${e.reason()}")
    }
}
```

Compile it with `kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/test/kotlin/Example.kt` and run it with the library file named:

```
java --enable-native-access=ALL-UNNAMED -Dricemath.chem-props.lib=target/release/libricemath_chem_props_capi.so -cp classes:kotlin-stdlib.jar ExampleKt
```

It prints:

```text
vapor pressure: 0.15848931924611143
same value: true
has standard deviation: true
error kind: INVALID_INPUT
error field: t
error reason: must be finite
```

## How to read an error

A function that the C library rejects throws `ChempropsException`. It is an unchecked exception.
`kind()` is one of `INVALID_INPUT` (an input is not valid), `NO_VALUE` (the inputs are valid, but the result does not exist), `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`.
`field()` is the name of the input that failed, `reason()` is a short text, and `position()` counts the inputs from 0.
The program goes on after the exception. The library gives no status code as a number.
An array of the wrong length throws `IllegalArgumentException` before the C library is called.

## Numbers with a standard deviation

The call with `Measured` arguments has the same name as the plain call. A `Measured` is a value with its standard deviation: `Measured(300.0, 0.5)`. For an exact input use `Measured.exact(4.0)`.
The result is a `Propagated`. `value()` is the value, `stdDev()` is the standard deviation, `gradient` holds the partial derivatives and `warnings` holds the notes of the library, for example `near_limit: t`.
When the output does not exist, `isAvailable()` is false and `value()` throws; `gradient` and `warnings` stay readable.
The call with the suffix `Propagate` takes the values, the standard deviations and an optional correlation matrix `r` as arrays. Leave `r` out for independent inputs.

## Types

- `Double` is the f64 form. A function with `Float` arguments is the f32 form of the same function.
- A slice is a `DoubleArray` or a `FloatArray`. A function that needs a fixed count (for example 5 coefficients) checks it.
- `parseRecord` gives a `ChempropsRecord`, or `null` for an empty line or a line that starts with `#`.
- Each call uses its own memory and keeps nothing after it. All functions are safe to call from more than one thread.
- Arguments are named in lowerCamelCase: `eps_k` is `epsK`.

## Functions

Each line is one function. The f32 form (`Float`) and the form with a standard deviation (`Measured`, `Propagate`) share the line of the function. Units are in the Inputs and Result columns.
There are no `bulk` or `batch` calls in this package unless a line below shows one.

<!-- BEGIN generated: function table (tools/gen_kotlin.py) -->

| Function | Forms | In plain words | Inputs | Result |
| --- | --- | --- | --- | --- |
| `version` | `version(): String` | Returns the version of the C library. | - | - |
| `isInchikey` | `isInchikey(key: String): Boolean` | Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical. | `key`: the text to check. | True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists. |
| `parseRecord` | `parseRecord(line: String): ChempropsRecord?` | Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line. | `line`: text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin`. | A record, or nothing for an empty line or a line that starts with `#`. |
| `recordEval` | `recordEval(record: ChempropsRecord, t: Double): Double`<br>`recordEval(record: ChempropsRecord, t: Float): Float`<br>`recordEval(record: ChempropsRecord, t: Measured): Propagated` | Works out the property of a record at a temperature. It picks the right equation from the form of the record. | `record`: a record from `parse_record`. `t`: temperature in K (above 0, from `tmin` to `tmax` of the record). | The property, in the unit of the coefficients of the record. |
| `cgTc` | `cgTc(sum: Double): Double`<br>`cgTc(sum: Float): Float`<br>`cgTc(sum: Measured): Propagated` | Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The critical temperature in K. |
| `cgPc` | `cgPc(sum: Double): Double`<br>`cgPc(sum: Float): Float`<br>`cgPc(sum: Measured): Propagated` | Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite). | The critical pressure in Pa. |
| `cgVc` | `cgVc(sum: Double): Double`<br>`cgVc(sum: Float): Float`<br>`cgVc(sum: Measured): Propagated` | Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method. | `sum`: the group sum (finite). | The critical volume in m³/mol. |
| `cgTb` | `cgTb(sum: Double): Double`<br>`cgTb(sum: Float): Float`<br>`cgTb(sum: Measured): Propagated` | Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The normal boiling point in K. |
| `cgTm` | `cgTm(sum: Double): Double`<br>`cgTm(sum: Float): Float`<br>`cgTm(sum: Measured): Propagated` | Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The melting point in K. |
| `cgOmega` | `cgOmega(sum: Double): Double`<br>`cgOmega(sum: Float): Float`<br>`cgOmega(sum: Measured): Propagated` | Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method. | `sum`: the group sum (finite, above 0). | The acentric factor. It has no unit. |
| `rackettVolume` | `rackettVolume(tc: Double, pc: Double, zra: Double, t: Double): Double`<br>`rackettVolume(tc: Float, pc: Float, zra: Float, t: Float): Float`<br>`rackettVolume(tc: Measured, pc: Measured, zra: Measured, t: Measured): Propagated` | Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `zra`: the Rackett factor (above 0, no unit). `t`: temperature in K (above 0, not above `tc`). | The molar volume in m³/mol. |
| `rackettVolumeRef` | `rackettVolumeRef(tc: Double, zra: Double, tRef: Double, vRef: Double, t: Double): Double`<br>`rackettVolumeRef(tc: Float, zra: Float, tRef: Float, vRef: Float, t: Float): Float`<br>`rackettVolumeRef(tc: Measured, zra: Measured, tRef: Measured, vRef: Measured, t: Measured): Propagated` | Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature. | `tc`: critical temperature in K (above 0). `zra`: the Rackett factor (above 0). `t_ref`: the known temperature in K (above 0, not above `tc`). `v_ref`: the volume at `t_ref` in m³/mol (above 0). `t`: new temperature in K (above 0, not above `tc`). | The molar volume at `t` in m³/mol. |
| `costaldVolume` | `costaldVolume(tc: Double, vStar: Double, omega: Double, t: Double): Double`<br>`costaldVolume(tc: Float, vStar: Float, omega: Float, t: Float): Float`<br>`costaldVolume(tc: Measured, vStar: Measured, omega: Measured, t: Measured): Propagated` | Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor. | `tc`: critical temperature in K (above 0). `v_star`: the characteristic volume in m³/mol (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0). The ratio `t / tc` must be from 0.25 to 0.95. | The molar volume in m³/mol. |
| `dippr100` | `dippr100(c: DoubleArray, t: Double): Double`<br>`dippr100(c: FloatArray, t: Float): Float` | Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature. | `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. |
| `dippr101` | `dippr101(c: DoubleArray, t: Double): Double`<br>`dippr101(c: FloatArray, t: Float): Float` | Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid. | `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. It is always above 0. |
| `dippr102` | `dippr102(c: DoubleArray, t: Double): Double`<br>`dippr102(c: FloatArray, t: Float): Float` | Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature. | `c`: four coefficients `[A, B, C, D]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. |
| `dippr104` | `dippr104(c: DoubleArray, t: Double): Double`<br>`dippr104(c: FloatArray, t: Float): Float` | Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas. | `c`: five coefficients `[A, B, C, D, E]` (finite). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. |
| `dippr105` | `dippr105(c: DoubleArray, t: Double): Double`<br>`dippr105(c: FloatArray, t: Float): Float` | Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit. | `c`: four coefficients `[A, B, C, D]` (finite; `B` and `C` above 0). `t`: temperature in K (above 0, not above `C`). | The property, in the unit of your coefficients. |
| `dippr106` | `dippr106(c: DoubleArray, tc: Double, t: Double): Double`<br>`dippr106(c: FloatArray, tc: Float, t: Float): Float` | Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension. | `c`: five coefficients `[A, B, C, D, E]` (finite). `tc`: critical temperature in K (finite, above 0). `t`: temperature in K (above 0, not above `tc`). | The property, in the unit of your coefficients. |
| `dippr107` | `dippr107(c: DoubleArray, t: Double): Double`<br>`dippr107(c: FloatArray, t: Float): Float` | Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form. | `c`: five coefficients `[A, B, C, D, E]` (finite; `C` and `E` above 0). `t`: temperature in K (above 0). | The property, in the unit of your coefficients. |
| `jobackTb` | `jobackTb(sum: Double): Double`<br>`jobackTb(sum: Float): Float`<br>`jobackTb(sum: Measured): Propagated` | Estimates the normal boiling point of a chemical from the groups in its molecule. | `sum`: the Joback group sum for boiling point (finite). | The normal boiling point in K. |
| `jobackTm` | `jobackTm(sum: Double): Double`<br>`jobackTm(sum: Float): Float`<br>`jobackTm(sum: Measured): Propagated` | Estimates the melting point of a chemical from the groups in its molecule. | `sum`: the Joback group sum for melting point (finite). | The melting point in K. |
| `jobackTc` | `jobackTc(tb: Double, sum: Double): Double`<br>`jobackTc(tb: Float, sum: Float): Float`<br>`jobackTc(tb: Measured, sum: Measured): Propagated` | Estimates the critical temperature of a chemical. You need its boiling point and its group sum. | `tb`: normal boiling point in K (above 0). `sum`: the Joback group sum for critical temperature (finite). | The critical temperature in K. |
| `jobackPc` | `jobackPc(atoms: Double, sum: Double): Double`<br>`jobackPc(atoms: Float, sum: Float): Float`<br>`jobackPc(atoms: Measured, sum: Measured): Propagated` | Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum. | `atoms`: the number of atoms in the molecule (finite, above 0). `sum`: the Joback group sum for critical pressure (finite). | The critical pressure in Pa. |
| `jobackVc` | `jobackVc(sum: Double): Double`<br>`jobackVc(sum: Float): Float`<br>`jobackVc(sum: Measured): Propagated` | Estimates the volume of one mole of a chemical at its critical point. | `sum`: the Joback group sum for critical volume (finite). | The critical volume in m³/mol. |
| `jobackHf` | `jobackHf(sum: Double): Double`<br>`jobackHf(sum: Float): Float`<br>`jobackHf(sum: Measured): Propagated` | Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements. | `sum`: the Joback group sum for enthalpy of formation (finite). | The enthalpy of formation in J/mol. It can be negative. |
| `jobackGf` | `jobackGf(sum: Double): Double`<br>`jobackGf(sum: Float): Float`<br>`jobackGf(sum: Measured): Propagated` | Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements. | `sum`: the Joback group sum for Gibbs energy (finite). | The Gibbs energy of formation in J/mol. It can be negative. |
| `jobackHvap` | `jobackHvap(sum: Double): Double`<br>`jobackHvap(sum: Float): Float`<br>`jobackHvap(sum: Measured): Propagated` | Estimates the heat that turns one mole of liquid into gas at the normal boiling point. | `sum`: the Joback group sum for enthalpy of vaporization (finite). | The enthalpy of vaporization in J/mol. |
| `jobackHfus` | `jobackHfus(sum: Double): Double`<br>`jobackHfus(sum: Float): Float`<br>`jobackHfus(sum: Measured): Propagated` | Estimates the heat that melts one mole of a solid at its melting point. | `sum`: the Joback group sum for enthalpy of fusion (finite). | The enthalpy of fusion in J/mol. |
| `jobackCp` | `jobackCp(sums: DoubleArray, t: Double): Double`<br>`jobackCp(sums: FloatArray, t: Float): Float` | Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule. | `sums`: four Joback group sums for the heat-capacity terms (finite). `t`: temperature in K (above 0). | The heat capacity in J/(mol K). |
| `jobackViscosity` | `jobackViscosity(mw: Double, sums: DoubleArray, t: Double): Double`<br>`jobackViscosity(mw: Float, sums: FloatArray, t: Float): Float` | Estimates the viscosity of a liquid at a given temperature from the groups in its molecule. | `mw`: molar mass in g/mol (above 0). `sums`: two Joback group sums for viscosity (finite). `t`: temperature in K (above 0). | The viscosity in Pa s. |
| `lydersenTc` | `lydersenTc(tb: Double, sum: Double): Double`<br>`lydersenTc(tb: Float, sum: Float): Float`<br>`lydersenTc(tb: Measured, sum: Measured): Propagated` | Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum. | `tb`: normal boiling point in K (above 0). `sum`: the Lydersen group sum (finite). | The critical temperature in K. |
| `lydersenPc` | `lydersenPc(mw: Double, sum: Double): Double`<br>`lydersenPc(mw: Float, sum: Float): Float`<br>`lydersenPc(mw: Measured, sum: Measured): Propagated` | Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum. | `mw`: molar mass in g/mol (above 0). `sum`: the Lydersen group sum (finite). | The critical pressure in Pa. |
| `lydersenVc` | `lydersenVc(sum: Double): Double`<br>`lydersenVc(sum: Float): Float`<br>`lydersenVc(sum: Measured): Propagated` | Estimates the volume of one mole of a chemical at its critical point. | `sum`: the Lydersen group sum (finite). | The critical volume in m³/mol. |
| `nasa7CpR` | `nasa7CpR(a: DoubleArray, t: Double): Double`<br>`nasa7CpR(a: FloatArray, t: Float): Float` | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range. | `a`: seven coefficients (finite). `t`: temperature in K (above 0). | `cp / R`. It has no unit. |
| `nasa7HRt` | `nasa7HRt(a: DoubleArray, t: Double): Double`<br>`nasa7HRt(a: FloatArray, t: Float): Float` | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries. | `a`: seven coefficients (finite). `t`: temperature in K (above 0). | `h / (R t)`. It has no unit. |
| `nasa7SR` | `nasa7SR(a: DoubleArray, t: Double): Double`<br>`nasa7SR(a: FloatArray, t: Float): Float` | Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy. | `a`: seven coefficients (finite). `t`: temperature in K (above 0). | `s / R`. It has no unit. |
| `nasa9CpR` | `nasa9CpR(a: DoubleArray, t: Double): Double`<br>`nasa9CpR(a: FloatArray, t: Float): Float` | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers. | `a`: nine coefficients (finite). `t`: temperature in K (above 0). | `cp / R`. It has no unit. |
| `nasa9HRt` | `nasa9HRt(a: DoubleArray, t: Double): Double`<br>`nasa9HRt(a: FloatArray, t: Float): Float` | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers. | `a`: nine coefficients (finite). `t`: temperature in K (above 0). | `h / (R t)`. It has no unit. |
| `nasa9SR` | `nasa9SR(a: DoubleArray, t: Double): Double`<br>`nasa9SR(a: FloatArray, t: Float): Float` | Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers. | `a`: nine coefficients (finite). `t`: temperature in K (above 0). | `s / R`. It has no unit. |
| `shomateCp` | `shomateCp(c: DoubleArray, t: Double): Double`<br>`shomateCp(c: FloatArray, t: Float): Float` | Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers. | `c`: eight coefficients `[A, B, C, D, E, F, G, H]` (finite). `t`: temperature in K (above 0). | The heat capacity in J/(mol K). |
| `shomateEnthalpy` | `shomateEnthalpy(c: DoubleArray, t: Double): Double`<br>`shomateEnthalpy(c: FloatArray, t: Float): Float` | Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`. | `c`: eight coefficients (finite). `t`: temperature in K (above 0). | The enthalpy change from 298.15 K, in kJ/mol. |
| `shomateEntropy` | `shomateEntropy(c: DoubleArray, t: Double): Double`<br>`shomateEntropy(c: FloatArray, t: Float): Float` | Tells you the entropy of one mole of an ideal gas at the temperature `t`. | `c`: eight coefficients (finite). `t`: temperature in K (above 0). | The entropy in J/(mol K). |
| `letsouStielViscosity` | `letsouStielViscosity(tc: Double, pc: Double, omega: Double, mw: Double, t: Double): Double`<br>`letsouStielViscosity(tc: Float, pc: Float, omega: Float, mw: Float, t: Float): Float`<br>`letsouStielViscosity(tc: Measured, pc: Measured, omega: Measured, mw: Measured, t: Measured): Propagated` | Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0). | The viscosity in Pa s. |
| `chapmanEnskogViscosity` | `chapmanEnskogViscosity(mw: Double, sigma: Double, epsK: Double, t: Double): Double`<br>`chapmanEnskogViscosity(mw: Float, sigma: Float, epsK: Float, t: Float): Float`<br>`chapmanEnskogViscosity(mw: Measured, sigma: Measured, epsK: Measured, t: Measured): Propagated` | Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule. | `mw`: molar mass in g/mol (above 0). `sigma`: molecule diameter in angstrom (above 0). `eps_k`: energy ratio ε/k in K (above 0). `t`: temperature in K (above 0). | The viscosity in Pa s. |
| `satoRiedelConductivity` | `satoRiedelConductivity(tc: Double, tb: Double, mw: Double, t: Double): Double`<br>`satoRiedelConductivity(tc: Float, tb: Float, mw: Float, t: Float): Float`<br>`satoRiedelConductivity(tc: Measured, tb: Measured, mw: Measured, t: Measured): Propagated` | Estimates how well a liquid carries heat. You need its critical and boiling temperatures. | `tc`: critical temperature in K (above 0). `tb`: normal boiling point in K (above 0, below `tc`). `mw`: molar mass in g/mol (above 0). `t`: temperature in K (above 0, not above `tc`). | The thermal conductivity in W/(m K). |
| `euckenConductivity` | `euckenConductivity(mw: Double, cv: Double, eta: Double): Double`<br>`euckenConductivity(mw: Float, cv: Float, eta: Float): Float`<br>`euckenConductivity(mw: Measured, cv: Measured, eta: Measured): Propagated` | Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity. | `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0). | The thermal conductivity in W/(m K). |
| `euckenModifiedConductivity` | `euckenModifiedConductivity(mw: Double, cv: Double, eta: Double): Double`<br>`euckenModifiedConductivity(mw: Float, cv: Float, eta: Float): Float`<br>`euckenModifiedConductivity(mw: Measured, cv: Measured, eta: Measured): Propagated` | Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom. | `mw`: molar mass in g/mol (above 0). `cv`: heat capacity at constant volume in J/(mol K) (above 0). `eta`: viscosity in Pa s (above 0). | The thermal conductivity in W/(m K). |
| `antoinePressure` | `antoinePressure(a: Double, b: Double, c: Double, t: Double): Double`<br>`antoinePressure(a: Float, b: Float, c: Float, t: Float): Float`<br>`antoinePressure(a: Measured, b: Measured, c: Measured, t: Measured): Propagated` | Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid. | `a`, `b`, `c`: the Antoine numbers (finite; their unit follows your source). `t`: the temperature, in the unit of your numbers (finite, and `t + c` must be above 0). | The vapor pressure, in the pressure unit of your numbers. |
| `antoineTemperature` | `antoineTemperature(a: Double, b: Double, c: Double, p: Double): Double`<br>`antoineTemperature(a: Float, b: Float, c: Float, p: Float): Float`<br>`antoineTemperature(a: Measured, b: Measured, c: Measured, p: Measured): Propagated` | Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers. | `a`, `b`, `c`: the Antoine numbers (finite). `p`: the pressure, in the unit of your numbers (finite, above 0). | The temperature, in the unit of your numbers. |
| `wagnerPressure` | `wagnerPressure(coef: DoubleArray, tc: Double, pc: Double, t: Double): Double`<br>`wagnerPressure(coef: FloatArray, tc: Float, pc: Float, t: Float): Float` | Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit. | `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`). | The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`. |
| `wagner36Pressure` | `wagner36Pressure(coef: DoubleArray, tc: Double, pc: Double, t: Double): Double`<br>`wagner36Pressure(coef: FloatArray, tc: Float, pc: Float, t: Float): Float` | Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form. | `coef`: four Wagner numbers `[A, B, C, D]` (finite, no unit). `tc`: critical temperature in K (finite, above 0). `pc`: critical pressure (finite, above 0). `t`: temperature in K (finite, above 0, not above `tc`). | The vapor pressure, in the unit of `pc`. |
| `leeKeslerPressure` | `leeKeslerPressure(tc: Double, pc: Double, omega: Double, t: Double): Double`<br>`leeKeslerPressure(tc: Float, pc: Float, omega: Float, t: Float): Float`<br>`leeKeslerPressure(tc: Measured, pc: Measured, omega: Measured, t: Measured): Propagated` | Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). | The vapor pressure in Pa. |
| `ambroseWaltonPressure` | `ambroseWaltonPressure(tc: Double, pc: Double, omega: Double, t: Double): Double`<br>`ambroseWaltonPressure(tc: Float, pc: Float, omega: Float, t: Float): Float`<br>`ambroseWaltonPressure(tc: Measured, pc: Measured, omega: Measured, t: Measured): Propagated` | Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). | The vapor pressure in Pa. |
| `acentricFactor` | `acentricFactor(pc: Double, psat: Double): Double`<br>`acentricFactor(pc: Float, psat: Float): Float`<br>`acentricFactor(pc: Measured, psat: Measured): Propagated` | Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature. | `pc`: critical pressure (above 0). `psat`: vapor pressure at `t = 0.7 tc`, in the same unit as `pc` (above 0). | The acentric factor. It has no unit. |
| `leeKeslerAcentric` | `leeKeslerAcentric(tc: Double, pc: Double, tb: Double): Double`<br>`leeKeslerAcentric(tc: Float, pc: Float, tb: Float): Float`<br>`leeKeslerAcentric(tc: Measured, pc: Measured, tb: Measured): Propagated` | Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). | The acentric factor. It has no unit. |
| `watsonEnthalpy` | `watsonEnthalpy(tc: Double, tRef: Double, hRef: Double, n: Double, t: Double): Double`<br>`watsonEnthalpy(tc: Float, tRef: Float, hRef: Float, n: Float, t: Float): Float`<br>`watsonEnthalpy(tc: Measured, tRef: Measured, hRef: Measured, n: Measured, t: Measured): Propagated` | Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature. | `tc`: critical temperature in K (above 0). `t_ref`: the known temperature in K (above 0, below `tc`). `h_ref`: the heat at `t_ref` in J/mol (above 0). `n`: the Watson exponent (above 0; 0.38 is common). `t`: new temperature in K (above 0, not above `tc`). | The enthalpy of vaporization at `t`, in the unit of `h_ref`. |
| `pitzerEnthalpy` | `pitzerEnthalpy(tc: Double, omega: Double, t: Double): Double`<br>`pitzerEnthalpy(tc: Float, omega: Float, t: Float): Float`<br>`pitzerEnthalpy(tc: Measured, omega: Measured, t: Measured): Propagated` | Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor. | `tc`: critical temperature in K (above 0). `omega`: acentric factor (finite). `t`: temperature in K (above 0, not above `tc`). | The enthalpy of vaporization in J/mol. |
| `riedelEnthalpy` | `riedelEnthalpy(tc: Double, pc: Double, tb: Double): Double`<br>`riedelEnthalpy(tc: Float, pc: Float, tb: Float): Float`<br>`riedelEnthalpy(tc: Measured, pc: Measured, tb: Measured): Propagated` | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). | The enthalpy of vaporization at `tb` in J/mol. |
| `chenEnthalpy` | `chenEnthalpy(tc: Double, pc: Double, tb: Double): Double`<br>`chenEnthalpy(tc: Float, pc: Float, tb: Float): Float`<br>`chenEnthalpy(tc: Measured, pc: Measured, tb: Measured): Propagated` | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does. | `tc`: critical temperature in K (above 0). `pc`: critical pressure in Pa (above 0). `tb`: normal boiling point in K (above 0, below `tc`). | The enthalpy of vaporization at `tb` in J/mol. |
| `groupSum` | `groupSum(counts: DoubleArray, values: DoubleArray): Double`<br>`groupSum(counts: FloatArray, values: FloatArray): Float` | Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds. | `counts`: how many groups of each kind (finite, not below 0; fractions are allowed). `values`: the amount of each kind (finite; the same length as `counts`). | The sum of each count times its amount. An empty list gives 0. |
| `wagnerTemperature` | `wagnerTemperature(coef: DoubleArray, tc: Double, pc: Double, p: Double, tLo: Double, tHi: Double): Double`<br>`wagnerTemperature(coef: FloatArray, tc: Float, pc: Float, p: Float, tLo: Float, tHi: Float): Float` | Gives the temperature at which the Wagner 2.5-5 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`. | `coef`, `tc`, `pc`: as for `wagner_pressure`. `p`: the pressure, in the unit of `pc` (above 0). `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi <= tc`). | The temperature in K. |
| `wagner36Temperature` | `wagner36Temperature(coef: DoubleArray, tc: Double, pc: Double, p: Double, tLo: Double, tHi: Double): Double`<br>`wagner36Temperature(coef: FloatArray, tc: Float, pc: Float, p: Float, tLo: Float, tHi: Float): Float` | Gives the temperature at which the Wagner 3-6 vapor pressure equals `p`. It is the reverse of the forward function of the same name without `_temperature`. | The same as `wagner_temperature`, with the coefficients of a 3-6 fit. | The temperature in K. |
| `dippr100Temperature` | `dippr100Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double`<br>`dippr100Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float` | Gives the temperature at which DIPPR form 100 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr101Temperature` | `dippr101Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double`<br>`dippr101Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float` | Gives the temperature at which DIPPR form 101 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr102Temperature` | `dippr102Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double`<br>`dippr102Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float` | Gives the temperature at which DIPPR form 102 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 4 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr104Temperature` | `dippr104Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double`<br>`dippr104Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float` | Gives the temperature at which DIPPR form 104 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr105Temperature` | `dippr105Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double`<br>`dippr105Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float` | Gives the temperature at which DIPPR form 105 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 4 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr106Temperature` | `dippr106Temperature(c: DoubleArray, tc: Double, y: Double, tLo: Double, tHi: Double): Double`<br>`dippr106Temperature(c: FloatArray, tc: Float, y: Float, tLo: Float, tHi: Float): Float` | Gives the temperature at which DIPPR form 106 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `tc`: the critical temperature in K (`t_hi <= tc`). `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `dippr107Temperature` | `dippr107Temperature(c: DoubleArray, y: Double, tLo: Double, tHi: Double): Double`<br>`dippr107Temperature(c: FloatArray, y: Float, tLo: Float, tHi: Float): Float` | Gives the temperature at which DIPPR form 107 has the value `y`. It is the reverse of the forward function of the same name without `_temperature`. | `c`: your 5 coefficients of the form. `y`: the value, in the units of the form. `t_lo`, `t_hi`: the search range in K (`0 < t_lo < t_hi`). | The temperature in K. |
| `kayTc` | `kayTc(x: DoubleArray, tc: DoubleArray): Double`<br>`kayTc(x: FloatArray, tc: FloatArray): Float` | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. | `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. | The mixture value in the unit of the inputs. |
| `kayPc` | `kayPc(x: DoubleArray, pc: DoubleArray): Double`<br>`kayPc(x: FloatArray, pc: FloatArray): Float` | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. | `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. | The mixture value in the unit of the inputs. |
| `kayOmega` | `kayOmega(x: DoubleArray, omega: DoubleArray): Double`<br>`kayOmega(x: FloatArray, omega: FloatArray): Float` | The mole-fraction average of the critical temperature, critical pressure or acentric factor of the components. | `x`: mole fractions (finite, at least 0, sum 1 within 1e-9). `tc` (K), `pc` (one pressure unit) or `omega`: one value for each component, in the order of `x`. | The mixture value in the unit of the inputs. |
| `lorentzSigma` | `lorentzSigma(sigmaI: Double, sigmaJ: Double): Double`<br>`lorentzSigma(sigmaI: Float, sigmaJ: Float): Float`<br>`lorentzSigma(sigmaI: Measured, sigmaJ: Measured): Propagated` | The collision diameter of an unlike pair: the mean of the two diameters. | `sigma_i`, `sigma_j`: diameters above 0. | `(sigma_i + sigma_j) / 2`. |
| `berthelotEpsilon` | `berthelotEpsilon(epsI: Double, epsJ: Double, kIj: Double): Double`<br>`berthelotEpsilon(epsI: Float, epsJ: Float, kIj: Float): Float`<br>`berthelotEpsilon(epsI: Measured, epsJ: Measured, kIj: Measured): Propagated` | The energy parameter of an unlike pair, with an interaction parameter that you choose. | `eps_i`, `eps_j`: energies at least 0. `k_ij`: finite and below 1 (0 gives the plain geometric mean). | `(1 - k_ij) * sqrt(eps_i * eps_j)`. |
| `cgTcPropagate` | `cgTcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`cg_tc_u`](#cg_tc_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `cg_tc_u` and the full gradient, also for an exact input. |
| `cgPcPropagate` | `cgPcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`cg_pc_u`](#cg_pc_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `cg_pc_u` and the full gradient, also for an exact input. |
| `cgVcPropagate` | `cgVcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`cg_vc_u`](#cg_vc_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `cg_vc_u` and the full gradient, also for an exact input. |
| `cgTbPropagate` | `cgTbPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`cg_tb_u`](#cg_tb_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `cg_tb_u` and the full gradient, also for an exact input. |
| `cgTmPropagate` | `cgTmPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`cg_tm_u`](#cg_tm_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `cg_tm_u` and the full gradient, also for an exact input. |
| `cgOmegaPropagate` | `cgOmegaPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`cg_omega_u`](#cg_omega_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `cg_omega_u` and the full gradient, also for an exact input. |
| `rackettVolumePropagate` | `rackettVolumePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`rackett_volume_u`](#rackett_volume_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `rackett_volume_u` and the full gradient, also for an exact input. |
| `rackettVolumeRefPropagate` | `rackettVolumeRefPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`rackett_volume_ref_u`](#rackett_volume_ref_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `rackett_volume_ref_u` and the full gradient, also for an exact input. |
| `costaldVolumePropagate` | `costaldVolumePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`costald_volume_u`](#costald_volume_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `costald_volume_u` and the full gradient, also for an exact input. |
| `jobackTbPropagate` | `jobackTbPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`joback_tb_u`](#joback_tb_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `joback_tb_u` and the full gradient, also for an exact input. |
| `jobackTmPropagate` | `jobackTmPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`joback_tm_u`](#joback_tm_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `joback_tm_u` and the full gradient, also for an exact input. |
| `jobackTcPropagate` | `jobackTcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`joback_tc_u`](#joback_tc_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `joback_tc_u` and the full gradient, also for an exact input. |
| `jobackPcPropagate` | `jobackPcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`joback_pc_u`](#joback_pc_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `joback_pc_u` and the full gradient, also for an exact input. |
| `jobackVcPropagate` | `jobackVcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`joback_vc_u`](#joback_vc_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `joback_vc_u` and the full gradient, also for an exact input. |
| `jobackHfPropagate` | `jobackHfPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`joback_hf_u`](#joback_hf_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `joback_hf_u` and the full gradient, also for an exact input. |
| `jobackGfPropagate` | `jobackGfPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`joback_gf_u`](#joback_gf_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `joback_gf_u` and the full gradient, also for an exact input. |
| `jobackHvapPropagate` | `jobackHvapPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`joback_hvap_u`](#joback_hvap_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `joback_hvap_u` and the full gradient, also for an exact input. |
| `jobackHfusPropagate` | `jobackHfusPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`joback_hfus_u`](#joback_hfus_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `joback_hfus_u` and the full gradient, also for an exact input. |
| `lydersenTcPropagate` | `lydersenTcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`lydersen_tc_u`](#lydersen_tc_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `lydersen_tc_u` and the full gradient, also for an exact input. |
| `lydersenPcPropagate` | `lydersenPcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`lydersen_pc_u`](#lydersen_pc_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `lydersen_pc_u` and the full gradient, also for an exact input. |
| `lydersenVcPropagate` | `lydersenVcPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`lydersen_vc_u`](#lydersen_vc_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `lydersen_vc_u` and the full gradient, also for an exact input. |
| `letsouStielViscosityPropagate` | `letsouStielViscosityPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`letsou_stiel_viscosity_u`](#letsou_stiel_viscosity_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `letsou_stiel_viscosity_u` and the full gradient, also for an exact input. |
| `chapmanEnskogViscosityPropagate` | `chapmanEnskogViscosityPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`chapman_enskog_viscosity_u`](#chapman_enskog_viscosity_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `chapman_enskog_viscosity_u` and the full gradient, also for an exact input. |
| `satoRiedelConductivityPropagate` | `satoRiedelConductivityPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`sato_riedel_conductivity_u`](#sato_riedel_conductivity_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `sato_riedel_conductivity_u` and the full gradient, also for an exact input. |
| `euckenConductivityPropagate` | `euckenConductivityPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`eucken_conductivity_u`](#eucken_conductivity_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `eucken_conductivity_u` and the full gradient, also for an exact input. |
| `euckenModifiedConductivityPropagate` | `euckenModifiedConductivityPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`eucken_modified_conductivity_u`](#eucken_modified_conductivity_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `eucken_modified_conductivity_u` and the full gradient, also for an exact input. |
| `antoinePressurePropagate` | `antoinePressurePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`antoine_pressure_u`](#antoine_pressure_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `antoine_pressure_u` and the full gradient, also for an exact input. |
| `antoineTemperaturePropagate` | `antoineTemperaturePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`antoine_temperature_u`](#antoine_temperature_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `antoine_temperature_u` and the full gradient, also for an exact input. |
| `leeKeslerPressurePropagate` | `leeKeslerPressurePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`lee_kesler_pressure_u`](#lee_kesler_pressure_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `lee_kesler_pressure_u` and the full gradient, also for an exact input. |
| `ambroseWaltonPressurePropagate` | `ambroseWaltonPressurePropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`ambrose_walton_pressure_u`](#ambrose_walton_pressure_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `ambrose_walton_pressure_u` and the full gradient, also for an exact input. |
| `acentricFactorPropagate` | `acentricFactorPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`acentric_factor_u`](#acentric_factor_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `acentric_factor_u` and the full gradient, also for an exact input. |
| `leeKeslerAcentricPropagate` | `leeKeslerAcentricPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`lee_kesler_acentric_u`](#lee_kesler_acentric_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `lee_kesler_acentric_u` and the full gradient, also for an exact input. |
| `watsonEnthalpyPropagate` | `watsonEnthalpyPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`watson_enthalpy_u`](#watson_enthalpy_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `watson_enthalpy_u` and the full gradient, also for an exact input. |
| `pitzerEnthalpyPropagate` | `pitzerEnthalpyPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`pitzer_enthalpy_u`](#pitzer_enthalpy_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `pitzer_enthalpy_u` and the full gradient, also for an exact input. |
| `riedelEnthalpyPropagate` | `riedelEnthalpyPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`riedel_enthalpy_u`](#riedel_enthalpy_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `riedel_enthalpy_u` and the full gradient, also for an exact input. |
| `chenEnthalpyPropagate` | `chenEnthalpyPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`chen_enthalpy_u`](#chen_enthalpy_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `chen_enthalpy_u` and the full gradient, also for an exact input. |
| `lorentzSigmaPropagate` | `lorentzSigmaPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`lorentz_sigma_u`](#lorentz_sigma_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `lorentz_sigma_u` and the full gradient, also for an exact input. |
| `berthelotEpsilonPropagate` | `berthelotEpsilonPropagate(x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`berthelot_epsilon_u`](#berthelot_epsilon_u). It takes arrays and gives the gradient too. | An array of values, an array of standard deviations, and an optional correlation matrix (symmetric, diagonal 1, positive semidefinite). | The result of `berthelot_epsilon_u` and the full gradient, also for an exact input. |
| `recordEvalPropagate` | `recordEvalPropagate(record: ChempropsRecord, x: DoubleArray, u: DoubleArray, r: DoubleArray): Propagated` | The lower-level form of [`record_eval_u`](#record_eval_u). It takes arrays and gives the gradient too. | The record, an array of one value, an array of one standard deviation, and an optional 1 by 1 correlation matrix. | The result of `record_eval_u` and the gradient, also for an exact input. |

Not in this language: batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch, cg_tc_u, cg_pc_u, cg_vc_u, cg_tb_u, cg_tm_u, cg_omega_u, rackett_volume_u, rackett_volume_ref_u, costald_volume_u, joback_tb_u, joback_tm_u, joback_tc_u, joback_pc_u, joback_vc_u, joback_hf_u, joback_gf_u, joback_hvap_u, joback_hfus_u, lydersen_tc_u, lydersen_pc_u, lydersen_vc_u, lorentz_sigma_u, berthelot_epsilon_u, letsou_stiel_viscosity_u, chapman_enskog_viscosity_u, sato_riedel_conductivity_u, eucken_conductivity_u, eucken_modified_conductivity_u, antoine_pressure_u, antoine_temperature_u, record_eval_u, lee_kesler_pressure_u, ambrose_walton_pressure_u, acentric_factor_u, lee_kesler_acentric_u, watson_enthalpy_u, pitzer_enthalpy_u, riedel_enthalpy_u, chen_enthalpy_u.

### Functions without a Kotlin function

- `rm_chemprops_error_kind`: a Kotlin program reads the kind from ChempropsException, not from a status code.
- `rm_chemprops_error_kind_name`: a Kotlin program reads the kind from ChempropsException, not from a status code.
- `rm_chemprops_is_inchikey_f32`: it has no float input, so it has no float form.
- `rm_chemprops_parse_record_f32`: it has no float input, so it has no float form.
- `rm_chemprops_cg_tc_ratio`: the forms of this language come with its own task.
- `rm_chemprops_cg_tc_i64`: the forms of this language come with its own task.
- `rm_chemprops_cg_pc_ratio`: the forms of this language come with its own task.
- `rm_chemprops_cg_pc_i64`: the forms of this language come with its own task.
- `rm_chemprops_cg_vc_ratio`: the forms of this language come with its own task.
- `rm_chemprops_cg_vc_i64`: the forms of this language come with its own task.
- `rm_chemprops_cg_tb_ratio`: the forms of this language come with its own task.
- `rm_chemprops_cg_tb_i64`: the forms of this language come with its own task.
- `rm_chemprops_cg_tm_ratio`: the forms of this language come with its own task.
- `rm_chemprops_cg_tm_i64`: the forms of this language come with its own task.
- `rm_chemprops_cg_omega_ratio`: the forms of this language come with its own task.
- `rm_chemprops_cg_omega_i64`: the forms of this language come with its own task.
- `rm_chemprops_rackett_volume_ratio`: the forms of this language come with its own task.
- `rm_chemprops_rackett_volume_i64`: the forms of this language come with its own task.
- `rm_chemprops_rackett_volume_ref_ratio`: the forms of this language come with its own task.
- `rm_chemprops_rackett_volume_ref_i64`: the forms of this language come with its own task.
- `rm_chemprops_costald_volume_ratio`: the forms of this language come with its own task.
- `rm_chemprops_costald_volume_i64`: the forms of this language come with its own task.
- `rm_chemprops_joback_tb_ratio`: the forms of this language come with its own task.
- `rm_chemprops_joback_tb_i64`: the forms of this language come with its own task.
- `rm_chemprops_joback_tm_ratio`: the forms of this language come with its own task.
- `rm_chemprops_joback_tm_i64`: the forms of this language come with its own task.
- `rm_chemprops_joback_tc_ratio`: the forms of this language come with its own task.
- `rm_chemprops_joback_tc_i64`: the forms of this language come with its own task.
- `rm_chemprops_joback_pc_ratio`: the forms of this language come with its own task.
- `rm_chemprops_joback_pc_i64`: the forms of this language come with its own task.
- `rm_chemprops_joback_vc_ratio`: the forms of this language come with its own task.
- `rm_chemprops_joback_vc_i64`: the forms of this language come with its own task.
- `rm_chemprops_joback_hf_ratio`: the forms of this language come with its own task.
- `rm_chemprops_joback_hf_i64`: the forms of this language come with its own task.
- `rm_chemprops_joback_gf_ratio`: the forms of this language come with its own task.
- `rm_chemprops_joback_gf_i64`: the forms of this language come with its own task.
- `rm_chemprops_joback_hvap_ratio`: the forms of this language come with its own task.
- `rm_chemprops_joback_hvap_i64`: the forms of this language come with its own task.
- `rm_chemprops_joback_hfus_ratio`: the forms of this language come with its own task.
- `rm_chemprops_joback_hfus_i64`: the forms of this language come with its own task.
- `rm_chemprops_lydersen_tc_ratio`: the forms of this language come with its own task.
- `rm_chemprops_lydersen_tc_i64`: the forms of this language come with its own task.
- `rm_chemprops_lydersen_pc_ratio`: the forms of this language come with its own task.
- `rm_chemprops_lydersen_pc_i64`: the forms of this language come with its own task.
- `rm_chemprops_lydersen_vc_ratio`: the forms of this language come with its own task.
- `rm_chemprops_lydersen_vc_i64`: the forms of this language come with its own task.
- `rm_chemprops_letsou_stiel_viscosity_ratio`: the forms of this language come with its own task.
- `rm_chemprops_letsou_stiel_viscosity_i64`: the forms of this language come with its own task.
- `rm_chemprops_chapman_enskog_viscosity_ratio`: the forms of this language come with its own task.
- `rm_chemprops_chapman_enskog_viscosity_i64`: the forms of this language come with its own task.
- `rm_chemprops_sato_riedel_conductivity_ratio`: the forms of this language come with its own task.
- `rm_chemprops_sato_riedel_conductivity_i64`: the forms of this language come with its own task.
- `rm_chemprops_eucken_conductivity_ratio`: the forms of this language come with its own task.
- `rm_chemprops_eucken_conductivity_i64`: the forms of this language come with its own task.
- `rm_chemprops_eucken_modified_conductivity_ratio`: the forms of this language come with its own task.
- `rm_chemprops_eucken_modified_conductivity_i64`: the forms of this language come with its own task.
- `rm_chemprops_antoine_pressure_ratio`: the forms of this language come with its own task.
- `rm_chemprops_antoine_pressure_i64`: the forms of this language come with its own task.
- `rm_chemprops_antoine_temperature_ratio`: the forms of this language come with its own task.
- `rm_chemprops_antoine_temperature_i64`: the forms of this language come with its own task.
- `rm_chemprops_lee_kesler_pressure_ratio`: the forms of this language come with its own task.
- `rm_chemprops_lee_kesler_pressure_i64`: the forms of this language come with its own task.
- `rm_chemprops_ambrose_walton_pressure_ratio`: the forms of this language come with its own task.
- `rm_chemprops_ambrose_walton_pressure_i64`: the forms of this language come with its own task.
- `rm_chemprops_acentric_factor_ratio`: the forms of this language come with its own task.
- `rm_chemprops_acentric_factor_i64`: the forms of this language come with its own task.
- `rm_chemprops_lee_kesler_acentric_ratio`: the forms of this language come with its own task.
- `rm_chemprops_lee_kesler_acentric_i64`: the forms of this language come with its own task.
- `rm_chemprops_watson_enthalpy_ratio`: the forms of this language come with its own task.
- `rm_chemprops_watson_enthalpy_i64`: the forms of this language come with its own task.
- `rm_chemprops_pitzer_enthalpy_ratio`: the forms of this language come with its own task.
- `rm_chemprops_pitzer_enthalpy_i64`: the forms of this language come with its own task.
- `rm_chemprops_riedel_enthalpy_ratio`: the forms of this language come with its own task.
- `rm_chemprops_riedel_enthalpy_i64`: the forms of this language come with its own task.
- `rm_chemprops_chen_enthalpy_ratio`: the forms of this language come with its own task.
- `rm_chemprops_chen_enthalpy_i64`: the forms of this language come with its own task.
- `rm_chemprops_lorentz_sigma_ratio`: the forms of this language come with its own task.
- `rm_chemprops_lorentz_sigma_i64`: the forms of this language come with its own task.
- `rm_chemprops_berthelot_epsilon_ratio`: the forms of this language come with its own task.
- `rm_chemprops_berthelot_epsilon_i64`: the forms of this language come with its own task.
- `rm_chemprops_note_text`: the Java package has no method for it.
- `rm_chemprops_cg_tc_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_cg_tc_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_cg_pc_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_cg_pc_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_cg_vc_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_cg_vc_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_cg_tb_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_cg_tb_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_cg_tm_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_cg_tm_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_cg_omega_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_cg_omega_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_rackett_volume_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_rackett_volume_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_rackett_volume_ref_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_rackett_volume_ref_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_costald_volume_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_costald_volume_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_joback_tb_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_joback_tb_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_joback_tm_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_joback_tm_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_joback_tc_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_joback_tc_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_joback_pc_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_joback_pc_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_joback_vc_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_joback_vc_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_joback_hf_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_joback_hf_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_joback_gf_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_joback_gf_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_joback_hvap_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_joback_hvap_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_joback_hfus_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_joback_hfus_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_lydersen_tc_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_lydersen_tc_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_lydersen_pc_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_lydersen_pc_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_lydersen_vc_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_lydersen_vc_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_letsou_stiel_viscosity_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_letsou_stiel_viscosity_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_chapman_enskog_viscosity_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_chapman_enskog_viscosity_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_sato_riedel_conductivity_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_sato_riedel_conductivity_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_eucken_conductivity_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_eucken_conductivity_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_eucken_modified_conductivity_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_eucken_modified_conductivity_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_antoine_pressure_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_antoine_pressure_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_antoine_temperature_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_antoine_temperature_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_lee_kesler_pressure_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_lee_kesler_pressure_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_ambrose_walton_pressure_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_ambrose_walton_pressure_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_acentric_factor_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_acentric_factor_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_lee_kesler_acentric_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_lee_kesler_acentric_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_watson_enthalpy_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_watson_enthalpy_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_pitzer_enthalpy_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_pitzer_enthalpy_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_riedel_enthalpy_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_riedel_enthalpy_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_chen_enthalpy_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_chen_enthalpy_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_lorentz_sigma_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_lorentz_sigma_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_berthelot_epsilon_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_berthelot_epsilon_propagate_f32`: the Java package has a propagate call with double arrays only.
- `rm_chemprops_record_eval_u_f32`: the Java package has one Measured form, with double numbers only.
- `rm_chemprops_record_eval_propagate_f32`: the Java package has a propagate call with double arrays only.

<!-- END generated: function table -->


## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
