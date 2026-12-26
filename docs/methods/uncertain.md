# Methods of src/uncertain.rs

## Measured accessors

`Measured<T>` holds a value and a standard deviation in the unit of the value. The four public methods are plain accessors and one checked constructor; they calculate no property.

**`Measured::new(value, std_dev)`.** Returns the pair. It checks only `std_dev`: it must be finite and not negative (tested as `std_dev.to_f64()`), else `UncertainError::BadStdDev`. The value is not checked here; the function that receives the number checks the range, as the plain call does.

**`Measured::exact(value)`.** Returns the pair with `std_dev` 0. No check.

**`Measured::value()`.** Returns the stored value. No check.

**`Measured::std_dev()`.** Returns the stored standard deviation. No check.

**Source.** These are definitions of this crate (a pair of numbers and the rule that a standard deviation is finite and not negative); there is no published source and none is needed.
