# pyrmathchemprops: notes for Python users

The examples use invented numbers that describe no fluid.

## Number types

Pass `float` or `int` values for real inputs.
Numerical functions return a Python `float`.
Do not pass strings: the compiled module raises `TypeError`, but the `ctypes` layer can convert them.
An `int` that is too large for a `float` raises `OverflowError`.

## Single precision

Each numerical function has a second form with the suffix `_f32`.
It rounds the inputs and the result to single precision.
It still returns a Python `float`.

```python
import pyrmathchemprops as chem

double = chem.antoine_pressure(4.5, 1500, -60, 400)
single = chem.antoine_pressure_f32(4.5, 1500, -60, 400)
assert type(single) is float
assert single != double
```

## Sequences and buffers

Some arguments take several numbers, for example the coefficients of `dippr_100`.
You can pass a `list`, a `tuple`, an `array.array` or a `memoryview`.
The argument must have a length, so a generator raises `TypeError`.
A fixed array with the wrong length raises `ValueError`.
`group_sum` takes two sequences of equal length, and both can be empty.
No function returns a list or a buffer.

```python
from array import array

import pyrmathchemprops as chem

assert chem.group_sum([1, 2], (3, 4)) == 11.0
assert chem.group_sum(array("d", [1, 2]), memoryview(array("d", [3, 4]))) == 11.0
```

## NaN and infinity

The functions check their inputs.
For example, a NaN coefficient or an infinite temperature raises `InvalidInputError`.
In an `_f32` form, a very large temperature such as `1e300` becomes infinite and fails.

```python
import math

import pyrmathchemprops as chem

try:
    chem.antoine_pressure(math.nan, 1500.0, -60.0, 400.0)
except chem.InvalidInputError as error:
    assert error.name == "a"
else:
    raise AssertionError
```

## Exceptions

A failed calculation raises a subclass of `ChemPropsError`.
The number `kind` is the low byte of the C status code in `status`.

| Class | `kind` | Rust error | Also a subclass of |
|---|---|---|---|
| `InvalidInputError` | 1 | `Error::InvalidInput` | `ValueError` |
| `NoValueError` | 2 | `Error::NoValue` | `ArithmeticError` |
| `NullPointerError` | 3 | none (C library) | no other class |
| `PanicError` | 4 | none (caught panic) | no other class |
| `UnknownError` | 5 or other | other variants | no other class |

The fields `name` and `reason` tell you which input failed and why.
The field `position` is the zero-based position of that input in the C function, or `None`.
A sequence of variable length counts as two C parameters.
A wrong argument type or array length raises `TypeError` or `ValueError`, not `ChemPropsError`.

```python
import pyrmathchemprops as chem

try:
    chem.rackett_volume(600.0, 4000000.0, 0.27, -1.0)
except ValueError as error:
    assert isinstance(error, chem.InvalidInputError)
    assert (error.kind, error.name, error.position) == (1, "t", 3)
else:
    raise AssertionError
```

## Keyword arguments

You can pass each argument of a function by position or by name.
No function has a default value for an argument.

```python
import pyrmathchemprops as chem

assert chem.antoine_pressure(a=4.5, b=1500.0, c=-60.0, t=400.0) > 0.0
```

## Threads and the GIL

You can call the functions from several threads.
The compiled module releases the GIL while the Rust code calculates a numerical result.
It converts the arguments before it releases the GIL.
In the `ctypes` layer, `ctypes` releases the GIL during the C call.
Do not change an input sequence or a `Record` while another thread uses it.

## Compiled module or ctypes layer

The package uses the compiled pyo3 module when Python can import it.
If not, it uses the `ctypes` layer and the C library.
The package does not report an error when it makes this change.
This code shows which one is in use:

```python
import sys

import pyrmathchemprops

compiled = "pyrmathchemprops._native_pyo3" in sys.modules
print("compiled module" if compiled else "ctypes layer")
```

## Differences from the Rust API

- Rust uses one generic function for `f32` and `f64`. Python has two names, with and without `_f32`.
- Rust numerical functions return a `Result`. Python returns the value or raises an exception.
- Rust takes fixed arrays and slices. Python takes sequences.
- Units are the same as in Rust.
- `is_inchikey_f32` exists and gives the same answer as `is_inchikey`.

```python
import pyrmathchemprops as chem

assert chem.is_inchikey("x") is False
assert chem.is_inchikey_f32("x") is False
```

## Records

`parse_record` returns a `Record` or raises an exception.
For a blank line or a comment line, the Rust function returns `None` inside its `Result`.
In Python, such a line gives a `Record` with `present == 0`.
A Python `Record` holds no compound key and no property text.
`record_eval` raises `InvalidInputError` for a record that is not present.

```python
import pyrmathchemprops as chem

record = chem.parse_record("# a comment")
assert record.present == 0
```

## Version

`pyrmathchemprops.__version__` is the version string of the code in use.

## More information

- [Install guide](python-install.md)
- [Wheel notes](python-wheels.md)
- [Python guide](python.md)
