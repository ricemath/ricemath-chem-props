# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-chem-props/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-chem-props/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-chem-props/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-chem-props/blob/main/vb/README.md)

Some numbers come from a measurement. A thermometer reads 400 K, but it may be wrong by 0.5 K. This page shows how to give the library such a number and how to read the result. You do not need this page to use the library. The plain calls in the other guides work without it.

## When to use it

Use a number with an uncertainty when you know how far each input can be wrong and you want to know how far the result can be wrong. Give each input as a pair: a value and a standard deviation, in that order. The standard deviation has the unit of its input. For a temperature it is a temperature difference. A standard deviation of 0 means the input is exact.

The result has the same value as the plain call, bit for bit. It also has a standard deviation, and it can have a warning. The function name is the plain name, with the suffix `_u` in Rust, Go and COBOL. In Python, R, JavaScript, Perl, MATLAB, Java, C#, Ada and Fortran the name does not change.

## Without uncertainty nothing changes

The plain call keeps its signature, its type hints, its error messages and its result type. It gives the same bits as before and it is not slower. It takes no new argument. You install nothing more. If you never use a number with an uncertainty, you can ignore this page.

## What the standard deviation means

The standard deviation of the result is a first-order estimate. The library takes the slope of the function at your values, and it combines the slopes with the standard deviations of the inputs. The variance of the result is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`. Here `g` is the slope with respect to input i, `u` is its standard deviation and `r` is the correlation matrix. When you give no correlation matrix, the inputs are independent.

A standard deviation that is negative, infinite or not a number gives an error that names `std_dev`.

## One example in each language

The example is the vapor pressure from an Antoine fit. The numbers are invented and describe no fluid. The plain call comes first. The uncertain call has one pair for each input, in the same order.

### Rust

Plain call and uncertain call:

```rust
use ricemath_chem_props::antoine_pressure;
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vapor::antoine_pressure_u;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let m = |value, std_dev| Measured::new(value, std_dev);
    let plain = antoine_pressure(4.5_f64, 1500.0, -60.0, 400.0)?;
    let r = antoine_pressure_u(
        m(4.5, 0.01)?,
        m(1500.0, 5.0)?,
        m(-60.0, 0.5)?,
        m(400.0, 0.5)?,
    )?;
    println!("plain = {plain}");
    println!("uncertain = {r}");
    Ok(())
}
```

Printed result:

```text
plain = 1.2252798573828638
uncertain = 1.2252798573828638 +/- 0.05645784003739876
```

The result is an `Uncertain` with the fields `value`, `std_dev` and `warning`. In Rust the `_u` functions of one module are in that module. The names of all of them are in [the function list](../pages/functions.md).

The `Measured` type is shared by the ricemath libraries (it comes from `ricemath-core`), so a measured value of this library can go into another ricemath library with no conversion.

### Go

The function has the suffix `U` and takes `Measured` values.

```go
result, err := chemprops.AntoinePressureU(chemprops.Measured{Value: 10.2, StdDev: 0.1}, chemprops.Measured{Value: 1600, StdDev: 16}, chemprops.Measured{Value: -50, StdDev: 0.5}, chemprops.Measured{Value: 350, StdDev: 3.5})
if err != nil {
	panic(err)
}
fmt.Printf("value: %.10g\n", result.Value)
fmt.Printf("std dev: %.4g\n", result.StdDev)
```

```text
value: 73564.22545
std dev: 2.195e+04
```

### Java

Plain call and uncertain call:

```java
double p = ChemProps.antoinePressure(4.0, 1200.0, -50.0, 300.0);
Propagated p = ChemProps.antoinePressure(Measured.exact(4.0), Measured.exact(1200.0), Measured.exact(-50.0), new Measured(300.0, 0.5));
```

### C# and .NET

Plain call and uncertain call:

```csharp
double p = ChemProps.AntoinePressure(4.0, 1200.0, -50.0, 300.0);
Propagated r = ChemProps.AntoinePressure(Measured.Exact(4.0), Measured.Exact(1200.0), Measured.Exact(-50.0), new Measured(300.0, 0.5));
```

### JavaScript, Perl and MATLAB

These three languages count the inputs as independent. You can not give a correlation to the short call. The pages of these languages show the same call for `lorentz_sigma`, a small function whose result you can check by hand.

JavaScript:

```js
const plain = f.lorentzSigma(3, 4);
const r = f.lorentzSigma({ value: 3, stdDev: 0.1 }, { value: 4, stdDev: 0.1 });
```

Perl:

```perl
my $plain = lorentz_sigma( 3, 4 );    # 3.5, a plain number
my $r     = lorentz_sigma( { value => 3, std_dev => 0.1 }, { value => 4, std_dev => 0.1 } );
```

MATLAB:

```matlab
plain = ricemath.chemprops.lorentz_sigma(3, 4);    % 3.5, a plain number
r = ricemath.chemprops.lorentz_sigma(struct('value', 3, 'std_dev', 0.1), ...
                                     struct('value', 4, 'std_dev', 0.1));
```

### Python and R

You supply a class for a measured number: it has a nominal value and a standard deviation. The call keeps its name and its argument order.

```python
plain = chem.lorentz_sigma(3.0, 5.0)  # plain call, plain float
measured = chem.lorentz_sigma(Measured(3.0, 0.1, 1.0), 5.0)  # same name, same argument order
```

```r
plain <- lorentz_sigma(3.0, 5.0)         # plain call
measured <- lorentz_sigma(x, 5.0)        # x is an "uncertain" object; same call form
```

### Ada, Fortran, COBOL and Excel

Ada, Fortran and COBOL take a measured record with a value and a standard deviation. Excel has the functions with the ending `_U` that take the values and then the standard deviations from cells. Their pages have the exact calls: [Ada](../ada.md), [Fortran](../../fortran/README.md), [COBOL](../../cobol/README.md) and [Excel](../excel.md).

## How a warning looks

A warning says that the point is near the end of the range of an input: the value plus or minus 2 standard deviations leaves the range. You still get the full result. The warning is called `near_limit` and it names the input. It is not an error and it is never silent.

In Rust the field `warning` holds it, and printing the result shows it. This example puts `t + c` at 1, with a standard deviation of 1 for `t`. The range needs `t + c` above 0.

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vapor::antoine_pressure_u;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let m = |value, std_dev| Measured::new(value, std_dev);
    let r = antoine_pressure_u(
        m(4.5, 0.0)?,
        m(1.0, 0.0)?,
        m(-60.0, 0.0)?,
        m(61.0, 1.0)?,
    )?;
    println!("{r}");
    println!("{}", r.warning.is_some());
    Ok(())
}
```

Printed result:

```text
3162.277660168379 +/- 7281.413400211801 (warning: near_limit: t)
true
```

In the other languages the warning is shown like this:

| Language | The warning |
|---|---|
| Go | the field `Warning` of the result is not `nil` |
| Java | `warnings()` of the result `Propagated` |
| C# | `Warnings` of the result `Propagated`; `ToString` shows them |
| Python | a `NearLimitWarning` |
| JavaScript | the field `warnings` of the result |
| Perl | a `carp` message `near_limit` that names the input |
| MATLAB | a MATLAB warning with the identifier `ricemath:chemprops:near_limit` |
| R | a warning with the text `near_limit` |

A nominal value that is outside the range is an error, as in the plain call.

Near a corner of a formula, where the formula changes, the library gives the result with a `near_limit` warning. It gives the larger of the possible standard deviations plus the step of the value across the corner, so the result never says it is more exact than it is.

## An output that is not available

Near a jump of a formula, the step of the value across the jump is larger than the standard deviation can describe. Then the library does not give a wrong plus or minus. That output is unavailable, and the reason says why. The other outputs of the same call are normal. A function with one output gives an error that names the reason. In Rust that is `UncertainError::Unavailable`, in Go it is `*UnavailableError`.

What to do: use a smaller standard deviation, move the nominal value away from the jump, or use the plain call and decide for yourself which side of the jump holds.

## Correlated inputs

When two inputs share the same error, for example two numbers from the same instrument, they are not independent. In Rust use the function with the suffix `_propagate`. It takes arrays of values and standard deviations, and a correlation matrix. It gives the slopes too. A matrix of ones means that the inputs are fully correlated. With no matrix, the inputs are independent. This example compares the two for the Antoine numbers `b` and `c`, with the other inputs exact.

```rust
use ricemath_chem_props::vapor::antoine_pressure_propagate;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let x = [4.5_f64, 1500.0, -60.0, 400.0];
    let u = [0.0, 5.0, 0.5, 0.0];
    let independent = antoine_pressure_propagate(x, u, None)?;
    let mut r = [[0.0_f64; 4]; 4];
    for (i, row) in r.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    r[1][2] = 0.9;
    r[2][1] = 0.9;
    let linked = antoine_pressure_propagate(x, u, Some(&r))?;
    println!("independent: {}", independent.output.std_dev);
    println!("linked: {}", linked.output.std_dev);
    Ok(())
}
```

Printed result:

```text
independent: 0.045348193631764094
linked: 0.026257516591525726
```

## The method is first order

The standard deviation uses the slope at your values only. When the function bends strongly within one standard deviation, the real spread is not the same as the one given. Near a pole, or near the end of a range, treat the result with care, and read the warning.

## Which functions have it

[The function list](../pages/functions.md) names the uncertain form of each function, the limits and corners that give a warning, and the jumps where an output is unavailable. A function that is not in the list takes plain numbers only. Back to the [guides](index.md).

## Measured coefficient forms

These Rust module functions accept measured coefficients and physical inputs independently.
Inverse temperature bounds remain exact settings. The result uses the plain function units.

- [`dippr_100_u`](#dippr_100_u): uncertainty of `dippr::dippr_100`, in the plain result units.
- [`dippr_101_u`](#dippr_101_u): uncertainty of `dippr::dippr_101`, in the plain result units.
- [`dippr_102_u`](#dippr_102_u): uncertainty of `dippr::dippr_102`, in the plain result units.
- [`dippr_104_u`](#dippr_104_u): uncertainty of `dippr::dippr_104`, in the plain result units.
- [`dippr_105_u`](#dippr_105_u): uncertainty of `dippr::dippr_105`, in the plain result units.
- [`dippr_106_u`](#dippr_106_u): uncertainty of `dippr::dippr_106`, in the plain result units.
- [`dippr_107_u`](#dippr_107_u): uncertainty of `dippr::dippr_107`, in the plain result units.
- [`wagner_temperature_u`](#wagner_temperature_u): uncertainty of `inverse::wagner_temperature`, in the plain result units.
- [`wagner36_temperature_u`](#wagner36_temperature_u): uncertainty of `inverse::wagner36_temperature`, in the plain result units.
- [`dippr_100_temperature_u`](#dippr_100_temperature_u): uncertainty of `inverse::dippr_100_temperature`, in the plain result units.
- [`dippr_101_temperature_u`](#dippr_101_temperature_u): uncertainty of `inverse::dippr_101_temperature`, in the plain result units.
- [`dippr_102_temperature_u`](#dippr_102_temperature_u): uncertainty of `inverse::dippr_102_temperature`, in the plain result units.
- [`dippr_104_temperature_u`](#dippr_104_temperature_u): uncertainty of `inverse::dippr_104_temperature`, in the plain result units.
- [`dippr_105_temperature_u`](#dippr_105_temperature_u): uncertainty of `inverse::dippr_105_temperature`, in the plain result units.
- [`dippr_107_temperature_u`](#dippr_107_temperature_u): uncertainty of `inverse::dippr_107_temperature`, in the plain result units.
- [`dippr_106_temperature_u`](#dippr_106_temperature_u): uncertainty of `inverse::dippr_106_temperature`, in the plain result units.
- [`joback_cp_u`](#joback_cp_u): uncertainty of `joback::joback_cp`, in the plain result units.
- [`joback_viscosity_u`](#joback_viscosity_u): uncertainty of `joback::joback_viscosity`, in the plain result units.
- [`nasa7_cp_r_u`](#nasa7_cp_r_u): uncertainty of `nasa::nasa7_cp_r`, in the plain result units.
- [`nasa7_h_rt_u`](#nasa7_h_rt_u): uncertainty of `nasa::nasa7_h_rt`, in the plain result units.
- [`nasa7_s_r_u`](#nasa7_s_r_u): uncertainty of `nasa::nasa7_s_r`, in the plain result units.
- [`nasa9_cp_r_u`](#nasa9_cp_r_u): uncertainty of `nasa::nasa9_cp_r`, in the plain result units.
- [`nasa9_h_rt_u`](#nasa9_h_rt_u): uncertainty of `nasa::nasa9_h_rt`, in the plain result units.
- [`nasa9_s_r_u`](#nasa9_s_r_u): uncertainty of `nasa::nasa9_s_r`, in the plain result units.
- [`shomate_cp_u`](#shomate_cp_u): uncertainty of `nasa::shomate_cp`, in the plain result units.
- [`shomate_enthalpy_u`](#shomate_enthalpy_u): uncertainty of `nasa::shomate_enthalpy`, in the plain result units.
- [`shomate_entropy_u`](#shomate_entropy_u): uncertainty of `nasa::shomate_entropy`, in the plain result units.
- [`wagner_pressure_u`](#wagner_pressure_u): uncertainty of `vapor::wagner_pressure`, in the plain result units.
- [`wagner36_pressure_u`](#wagner36_pressure_u): uncertainty of `vapor::wagner36_pressure`, in the plain result units.

### `dippr_100_u`

**In plain words:** Evaluates `dippr::dippr_100` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_100`](../../src/dippr.rs).

### `dippr_101_u`

**In plain words:** Evaluates `dippr::dippr_101` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_101`](../../src/dippr.rs).

### `dippr_102_u`

**In plain words:** Evaluates `dippr::dippr_102` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_102`](../../src/dippr.rs).

### `dippr_104_u`

**In plain words:** Evaluates `dippr::dippr_104` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_104`](../../src/dippr.rs).

### `dippr_105_u`

**In plain words:** Evaluates `dippr::dippr_105` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_105`](../../src/dippr.rs).

### `dippr_106_u`

**In plain words:** Evaluates `dippr::dippr_106` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_106`](../../src/dippr.rs).

### `dippr_107_u`

**In plain words:** Evaluates `dippr::dippr_107` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_107`](../../src/dippr.rs).

### `wagner_temperature_u`

**In plain words:** Evaluates `inverse::wagner_temperature` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`wagner_temperature`](../../src/inverse.rs).

### `wagner36_temperature_u`

**In plain words:** Evaluates `inverse::wagner36_temperature` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`wagner36_temperature`](../../src/inverse.rs).

### `dippr_100_temperature_u`

**In plain words:** Evaluates `inverse::dippr_100_temperature` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_100_temperature`](../../src/inverse.rs).

### `dippr_101_temperature_u`

**In plain words:** Evaluates `inverse::dippr_101_temperature` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_101_temperature`](../../src/inverse.rs).

### `dippr_102_temperature_u`

**In plain words:** Evaluates `inverse::dippr_102_temperature` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_102_temperature`](../../src/inverse.rs).

### `dippr_104_temperature_u`

**In plain words:** Evaluates `inverse::dippr_104_temperature` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_104_temperature`](../../src/inverse.rs).

### `dippr_105_temperature_u`

**In plain words:** Evaluates `inverse::dippr_105_temperature` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_105_temperature`](../../src/inverse.rs).

### `dippr_107_temperature_u`

**In plain words:** Evaluates `inverse::dippr_107_temperature` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_107_temperature`](../../src/inverse.rs).

### `dippr_106_temperature_u`

**In plain words:** Evaluates `inverse::dippr_106_temperature` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`dippr_106_temperature`](../../src/inverse.rs).

### `joback_cp_u`

**In plain words:** Evaluates `joback::joback_cp` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`joback_cp`](../../src/joback.rs).

### `joback_viscosity_u`

**In plain words:** Evaluates `joback::joback_viscosity` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`joback_viscosity`](../../src/joback.rs).

### `nasa7_cp_r_u`

**In plain words:** Evaluates `nasa::nasa7_cp_r` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`nasa7_cp_r`](../../src/nasa.rs).

### `nasa7_h_rt_u`

**In plain words:** Evaluates `nasa::nasa7_h_rt` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`nasa7_h_rt`](../../src/nasa.rs).

### `nasa7_s_r_u`

**In plain words:** Evaluates `nasa::nasa7_s_r` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`nasa7_s_r`](../../src/nasa.rs).

### `nasa9_cp_r_u`

**In plain words:** Evaluates `nasa::nasa9_cp_r` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`nasa9_cp_r`](../../src/nasa.rs).

### `nasa9_h_rt_u`

**In plain words:** Evaluates `nasa::nasa9_h_rt` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`nasa9_h_rt`](../../src/nasa.rs).

### `nasa9_s_r_u`

**In plain words:** Evaluates `nasa::nasa9_s_r` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`nasa9_s_r`](../../src/nasa.rs).

### `shomate_cp_u`

**In plain words:** Evaluates `nasa::shomate_cp` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`shomate_cp`](../../src/nasa.rs).

### `shomate_enthalpy_u`

**In plain words:** Evaluates `nasa::shomate_enthalpy` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`shomate_enthalpy`](../../src/nasa.rs).

### `shomate_entropy_u`

**In plain words:** Evaluates `nasa::shomate_entropy` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`shomate_entropy`](../../src/nasa.rs).

### `wagner_pressure_u`

**In plain words:** Evaluates `vapor::wagner_pressure` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`wagner_pressure`](../../src/vapor.rs).

### `wagner36_pressure_u`

**In plain words:** Evaluates `vapor::wagner36_pressure` and propagates independent input standard deviations.

**Inputs:** Measured coefficient arrays and physical scalar inputs; exact solver bounds.

**Result:** The plain value bit for bit, its standard deviation in the same units, and an optional near-limit warning.

**It fails when:** The nominal call fails, a varied input has no finite converged slope, or the output deviation overflows.

**Method:** First-order independent propagation using checked central differences.

Precision: derivatives use f64; the nominal value retains the caller type. This local linear estimate does not represent correlations. See [`wagner36_pressure`](../../src/vapor.rs).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
