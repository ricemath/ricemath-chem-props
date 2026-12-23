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


## Inverse functions and mixture rules

### `wagner_temperature`

`wagner_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```perl
use Math::RiceMath::ChemProps qw(wagner_temperature);
printf "%.6f\n", wagner_temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0);
```

Result (six decimal places): `250.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `wagner36_temperature`

`wagner36_temperature(coef, tc, pc, p, t_lo, t_hi)`

Inputs: `coef`: finite coefficients; `tc`: positive temperature in K; `pc`: finite caller values; `p`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```perl
use Math::RiceMath::ChemProps qw(wagner36_temperature);
printf "%.6f\n", wagner36_temperature([-7.8, 1.6, -2.1, -2.9], 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0);
```

Result (six decimal places): `250.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `dippr_100_temperature`

`dippr_100_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```perl
use Math::RiceMath::ChemProps qw(dippr_100_temperature);
printf "%.6f\n", dippr_100_temperature([2.0, 0.5, 0.0, 0.0, 0.0], 127.0, 200.0, 450.0);
```

Result (six decimal places): `250.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `dippr_101_temperature`

`dippr_101_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```perl
use Math::RiceMath::ChemProps qw(dippr_101_temperature);
printf "%.6f\n", dippr_101_temperature([1.0, -100.0, 0.0, 0.0, 0.0], 1.8221188003905089, 200.0, 450.0);
```

Result (six decimal places): `250.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `dippr_102_temperature`

`dippr_102_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```perl
use Math::RiceMath::ChemProps qw(dippr_102_temperature);
printf "%.6f\n", dippr_102_temperature([1.0, 1.0, 0.0, 0.0], 250.0, 200.0, 450.0);
```

Result (six decimal places): `250.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `dippr_104_temperature`

`dippr_104_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```perl
use Math::RiceMath::ChemProps qw(dippr_104_temperature);
printf "%.6f\n", dippr_104_temperature([1.0, 100.0, 0.0, 0.0, 0.0], 1.4, 200.0, 450.0);
```

Result (six decimal places): `250.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `dippr_105_temperature`

`dippr_105_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```perl
use Math::RiceMath::ChemProps qw(dippr_105_temperature);
printf "%.6f\n", dippr_105_temperature([1.0, 0.25, 600.0, 0.3], 13.008606632701007, 200.0, 450.0);
```

Result (six decimal places): `250.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `dippr_106_temperature`

`dippr_106_temperature(c, tc, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `tc`: positive temperature in K; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```perl
use Math::RiceMath::ChemProps qw(dippr_106_temperature);
printf "%.6f\n", dippr_106_temperature([0.5, 0.3, 0.0, 0.0, 0.0], 600.0, 0.4253486341099755, 200.0, 450.0);
```

Result (six decimal places): `250.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `dippr_107_temperature`

`dippr_107_temperature(c, y, t_lo, t_hi)`

Inputs: `c`: finite coefficients; `y`: finite caller values; `t_lo`: positive temperature in K; `t_hi`: positive temperature in K. Result: one number in K.

Bounds must be positive, ordered and inside the forward form domain. A non-monotone form or target outside the range has no value.

```perl
use Math::RiceMath::ChemProps qw(dippr_107_temperature);
printf "%.6f\n", dippr_107_temperature([1.0, 100.0, 500.0, 0.0, 300.0], 31.408731935228438, 200.0, 450.0);
```

Result (six decimal places): `250.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `kay_tc`

`kay_tc(x, tc)`

Inputs: `x`: nonnegative fractions that sum to one; `tc`: finite caller values. Result: one number in K.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```perl
use Math::RiceMath::ChemProps qw(kay_tc);
printf "%.6f\n", kay_tc([0.25, 0.75], [400.0, 520.0]);
```

Result (six decimal places): `490.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `kay_pc`

`kay_pc(x, pc)`

Inputs: `x`: nonnegative fractions that sum to one; `pc`: finite caller values. Result: one number in the input pressure unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```perl
use Math::RiceMath::ChemProps qw(kay_pc);
printf "%.6f\n", kay_pc([0.25, 0.75], [4000000.0, 3100000.0]);
```

Result (six decimal places): `3325000.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `kay_omega`

`kay_omega(x, omega)`

Inputs: `x`: nonnegative fractions that sum to one; `omega`: finite caller values. Result: one number in dimensionless.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```perl
use Math::RiceMath::ChemProps qw(kay_omega);
printf "%.6f\n", kay_omega([0.25, 0.75], [0.1, 0.3]);
```

Result (six decimal places): `0.250000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `lorentz_sigma`

`lorentz_sigma(sigma_i, sigma_j)`

Inputs: `sigma_i`: finite caller values; `sigma_j`: finite caller values. Result: one number in the input length unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```perl
use Math::RiceMath::ChemProps qw(lorentz_sigma);
printf "%.6f\n", lorentz_sigma(3.0, 4.0);
```

Result (six decimal places): `3.500000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

### `berthelot_epsilon`

`berthelot_epsilon(eps_i, eps_j, k_ij)`

Inputs: `eps_i`: finite caller values; `eps_j`: finite caller values; `k_ij`: finite caller values. Result: one number in the input energy or temperature unit.

Kay arrays must have the same nonzero length and fractions must sum to one. Critical values and diameters must be positive. Energies may be zero. k_ij must be less than one.

```perl
use Math::RiceMath::ChemProps qw(berthelot_epsilon);
printf "%.6f\n", berthelot_epsilon(100.0, 400.0, 0.0);
```

Result (six decimal places): `200.000000`. The `_f32` function takes the same arguments in single precision. Invalid input raises `Math::RiceMath::ChemProps::Error::InvalidInput`; a failed inverse raises `Math::RiceMath::ChemProps::Error::NoValue`.

