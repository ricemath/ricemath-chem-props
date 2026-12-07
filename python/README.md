# pyrmchemprops

Python package of the `ricemath-chem-props` Rust crate. The platform wheel holds the
crate's C library in `pyrmchemprops/_lib/`; the package calls it through standard-library
`ctypes`. There is no runtime dependency and no embedded property data: all coefficients
and group contributions are caller inputs.

```sh
pip install pyrmchemprops
```

```python
import pyrmchemprops
```

The full guide is `docs/python.md` in the source repository:
<https://github.com/ricemath/ricemath-chem-props-rust>.

Licensed under either of the MIT licence or the Apache License, Version 2.0, at your option.
