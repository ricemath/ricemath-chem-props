# Math::RiceMath::ChemProps

This Perl module calculates the properties of one pure chemical.
Examples are vapor pressure, heat capacity, liquid volume and transport properties.
You give the coefficients of the chemical. The module holds no property data.

The module binds the C library of ricemath-chem-props with FFI::Platypus.
Download a prebuilt C archive from https://github.com/ricemath/ricemath-chem-props/releases.

## Install

```sh
cpanm Math::RiceMath::ChemProps
```

Set `RICEMATH_CHEM_PROPS_LIB` to the path of the C library.
The file is `libricemath_chem_props_capi.so` on Linux, `libricemath_chem_props_capi.dylib` on macOS and `ricemath_chem_props_capi.dll` on Windows.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::ChemProps qw(antoine_pressure);

my $pressure = antoine_pressure( 10.0, 1500.0, 230.0, 350.0 );
print "pressure: $pressure\n";
```

The numbers above are invented inputs.
See https://github.com/ricemath/ricemath-chem-props/blob/HEAD/docs/perl.md for every function.
### wagner_temperature

`wagner_temperature(coef, tc, pc, p, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `coef`: 4 finite coefficients; `tc`: a finite scalar; `pc`: a finite scalar; `p`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `wagner_temperature` | K |
| `wagner_temperature_f32` | same, with float inputs |

<!-- expansion-example: wagner_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(wagner_temperature);
printf "%.6f\n", wagner_temperature( [-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### wagner36_temperature

`wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `coef`: 4 finite coefficients; `tc`: a finite scalar; `pc`: a finite scalar; `p`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `wagner36_temperature` | K |
| `wagner36_temperature_f32` | same, with float inputs |

<!-- expansion-example: wagner36_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(wagner36_temperature);
printf "%.6f\n", wagner36_temperature( [-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_100_temperature

`dippr_100_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_100_temperature` | K |
| `dippr_100_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_100_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_100_temperature);
printf "%.6f\n", dippr_100_temperature( [2.0, 0.5, 0.0, 0.0, 0.0], 127.0, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_101_temperature

`dippr_101_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_101_temperature` | K |
| `dippr_101_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_101_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_101_temperature);
printf "%.6f\n", dippr_101_temperature( [1.0, -100.0, 0.0, 0.0, 0.0], 1.8221188003905089, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_102_temperature

`dippr_102_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 4 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_102_temperature` | K |
| `dippr_102_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_102_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_102_temperature);
printf "%.6f\n", dippr_102_temperature( [1.0, 1.0, 0.0, 0.0], 250.0, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_104_temperature

`dippr_104_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_104_temperature` | K |
| `dippr_104_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_104_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_104_temperature);
printf "%.6f\n", dippr_104_temperature( [1.0, 100.0, 0.0, 0.0, 0.0], 1.4, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_105_temperature

`dippr_105_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 4 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_105_temperature` | K |
| `dippr_105_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_105_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_105_temperature);
printf "%.6f\n", dippr_105_temperature( [1.0, 0.25, 600.0, 0.3], 13.008606632701007, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_106_temperature

`dippr_106_temperature(c, tc, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 5 finite coefficients; `tc`: a finite scalar; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_106_temperature` | K |
| `dippr_106_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_106_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_106_temperature);
printf "%.6f\n", dippr_106_temperature( [0.5, 0.3, 0.0, 0.0, 0.0], 600.0, 0.4253486341099755, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### dippr_107_temperature

`dippr_107_temperature(c, y, t_lo, t_hi)`

Finds the temperature for the requested property value. Inputs: `c`: 5 finite coefficients; `y`: a finite scalar; `t_lo`: a finite scalar; `t_hi`: a finite scalar. Temperatures and bounds are in K. Use `0 < t_lo < t_hi`, a strictly monotone range and a target inside the forward values. Wagner requires positive pressures and `t_hi <= tc`; DIPPR 106 also requires `t_hi <= tc`. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `dippr_107_temperature` | K |
| `dippr_107_temperature_f32` | same, with float inputs |

<!-- expansion-example: dippr_107_temperature -->

```perl example
use Math::RiceMath::ChemProps qw(dippr_107_temperature);
printf "%.6f\n", dippr_107_temperature( [1.0, 100.0, 500.0, 0.0, 300.0], 31.408731935228438, 200.0, 450.0 );
```

Printed result:

```text
250.000000
```

### kay_tc

`kay_tc(x, tc)`

Computes the mixture average. Inputs: `x`: a vector in component order; `tc`: a vector in component order. Vectors have the same nonzero length. Mole fractions are nonnegative and sum to 1 within `1e-9`. Critical temperatures and pressures are positive; acentric factors are finite. Result: K. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `kay_tc` | K |
| `kay_tc_f32` | same, with float inputs |

<!-- expansion-example: kay_tc -->

```perl example
use Math::RiceMath::ChemProps qw(kay_tc);
printf "%.6f\n", kay_tc( [0.25, 0.75], [400.0, 520.0] );
```

Printed result:

```text
490.000000
```

### kay_pc

`kay_pc(x, pc)`

Computes the mixture average. Inputs: `x`: a vector in component order; `pc`: a vector in component order. Vectors have the same nonzero length. Mole fractions are nonnegative and sum to 1 within `1e-9`. Critical temperatures and pressures are positive; acentric factors are finite. Result: the caller pressure unit. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `kay_pc` | the caller pressure unit |
| `kay_pc_f32` | same, with float inputs |

<!-- expansion-example: kay_pc -->

```perl example
use Math::RiceMath::ChemProps qw(kay_pc);
printf "%.6f\n", kay_pc( [0.25, 0.75], [4000000.0, 3100000.0] );
```

Printed result:

```text
3325000.000000
```

### kay_omega

`kay_omega(x, omega)`

Computes the mixture average. Inputs: `x`: a vector in component order; `omega`: a vector in component order. Vectors have the same nonzero length. Mole fractions are nonnegative and sum to 1 within `1e-9`. Critical temperatures and pressures are positive; acentric factors are finite. Result: dimensionless. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `kay_omega` | dimensionless |
| `kay_omega_f32` | same, with float inputs |

<!-- expansion-example: kay_omega -->

```perl example
use Math::RiceMath::ChemProps qw(kay_omega);
printf "%.6f\n", kay_omega( [0.25, 0.75], [0.1, 0.3] );
```

Printed result:

```text
0.250000
```

### lorentz_sigma

`lorentz_sigma(sigma_i, sigma_j)`

Combines the parameters of two unlike molecules. Inputs: `sigma_i`: a finite scalar; `sigma_j`: a finite scalar. Diameters are positive and use the same unit. Result: the input length unit. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `lorentz_sigma` | the input length unit |
| `lorentz_sigma_f32` | same, with float inputs |

<!-- expansion-example: lorentz_sigma -->

```perl example
use Math::RiceMath::ChemProps qw(lorentz_sigma);
printf "%.6f\n", lorentz_sigma( 3.0, 4.0 );
```

Printed result:

```text
3.500000
```

### berthelot_epsilon

`berthelot_epsilon(eps_i, eps_j, k_ij)`

Combines the parameters of two unlike molecules. Inputs: `eps_i`: a finite scalar; `eps_j`: a finite scalar; `k_ij`: a finite scalar. Energies are nonnegative and use the same unit. The dimensionless `k_ij` is less than 1. Result: the input energy unit. Errors: Invalid inputs raise an input error. A missing root, a nonmonotone range or an unrepresentable result raises a no-value error.

| Name | Result |
| --- | --- |
| `berthelot_epsilon` | the input energy unit |
| `berthelot_epsilon_f32` | same, with float inputs |

<!-- expansion-example: berthelot_epsilon -->

```perl example
use Math::RiceMath::ChemProps qw(berthelot_epsilon);
printf "%.6f\n", berthelot_epsilon( 100.0, 400.0, 0.0 );
```

Printed result:

```text
200.000000
```


