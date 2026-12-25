# pyrmathchemprops: notes for Python users

The examples use invented numbers that describe no fluid.
See also the [install guide](python-install.md) and the [Python guide](python.md).

## Number types

Pass `float` or `int` values for real inputs.
Numerical functions return a Python `float`.
Do not pass strings: the compiled module raises `TypeError`, but the `ctypes` layer can convert them.
An `int` that is too large for a `float` raises `OverflowError`.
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

You can pass each argument of a function by position or by name, for example `a=4.5`.
No function has a default value for an argument.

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
`pyrmathchemprops.__version__` is the version string of the code in use.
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

## Records

`parse_record` returns a `Record` or raises an exception.
For a blank line or a comment line, the Rust function returns `None` inside its `Result`.
In Python, such a line gives a `Record` with `present == 0`.
A Python `Record` holds no compound key and no property text.
`record_eval` raises `InvalidInputError` for a record that is not present.

## Source package and free-threaded Python

The source package holds the Rust sources of the library, of the C interface and of the pyo3 module. The pyo3 module links the C interface as a Rust library and keeps every exported C function in its own file, so the ctypes layer can load them from that file and the package needs no built C library.
The free-threaded wheels use the feature `free-threaded` of the pyo3 module, with no abi3 feature, and the module declares that it does not need the GIL.
The workflow builds both: the job `sdist` and the job `freethreaded` give artifacts with names that start with `extra-`, so the publish job does not upload them.
