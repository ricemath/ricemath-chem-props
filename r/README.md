# ricemathchemprops for R

This package calls the chem-props C library from R. Each function takes plain numbers and returns
a plain number.

## Quick start

The numbers are invented test values and describe no fluid.

```r
library(ricemathchemprops)

sigma <- lorentz_sigma(3.0, 5.0)
print(sigma)
```

## Measured inputs

A function also takes an S3 object of class `"uncertain"` in place of a plain number. The caller
supplies the class, the accessors `nominal()` and `std_dev()`, the operators `-`, `*`, `+` and the
optional `covariance(x, y)`. The function name and the argument order do not change. Plain calls do
not change: the same types and the same result bits, and no measured-number package is loaded.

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
