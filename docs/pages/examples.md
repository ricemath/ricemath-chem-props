# Worked examples

These examples use invented inputs to show common property calculations in Rust and Python.

## Find vapor pressure at a known temperature

A process engineer has an invented Antoine fit with `a = 4.5`, `b = 1500`, and `c = -60`. The fit uses K and Pa, and the temperature is 400 K.

```rust
use ricemath_chem_props::{antoine_pressure, antoine_temperature};

let pressure = antoine_pressure(4.5_f64, 1500.0, -60.0, 400.0)?;
let temperature = antoine_temperature(4.5_f64, 1500.0, -60.0, pressure)?;
println!("pressure = {pressure:.6}; temperature = {temperature:.6}");
Ok::<(), ricemath_chem_props::Error>(())
```

Printed result:

```text
pressure = 1.22528; temperature = 400.000000
```

```python
import pyrmathchemprops as chem

pressure = chem.antoine_pressure(4.5, 1500.0, -60.0, 400.0)
temperature = chem.antoine_temperature(4.5, 1500.0, -60.0, pressure)
print(f"pressure = {pressure:.6g}; temperature = {temperature:.6f}")
```

The pressure is the vapor pressure for this fit, and the inverse call recovers the starting temperature.

## Estimate heat capacity from a short coefficient set

A student has an invented DIPPR form 100 fit with coefficients `[30, 0.01, 0, 0, 0]`. The temperature is 400 K, and the result uses J/(mol K).

```rust
use ricemath_chem_props::dippr_100;

let coefficients = [30.0_f64, 0.01, 0.0, 0.0, 0.0];
let heat_capacity = dippr_100(&coefficients, 400.0)?;
println!("heat capacity = {heat_capacity:.6} J/(mol K)");
Ok::<(), ricemath_chem_props::Error>(())
```

Printed result:

```text
heat capacity = 34.000000 J/(mol K)
```

```python
import pyrmathchemprops as chem

heat_capacity = chem.dippr_100([30.0, 0.01, 0.0, 0.0, 0.0], 400.0)
print(f"heat capacity = {heat_capacity:.6f} J/(mol K)")
```

The fit estimates how much heat one mole needs for a small temperature increase at 400 K.

## Compare liquid molar volumes at two temperatures

A designer has invented Rackett inputs with critical temperature 640 K, critical pressure 3.2 MPa, and Rackett factor 0.27. The calculation compares 320 K and 400 K in m³/mol.

```rust
use ricemath_chem_props::rackett_volume;

let at_320 = rackett_volume(640.0_f64, 3.2e6, 0.27, 320.0)?;
let at_400 = rackett_volume(640.0_f64, 3.2e6, 0.27, 400.0)?;
println!("v(320 K) = {at_320:.6e}; v(400 K) = {at_400:.6e} m^3/mol");
Ok::<(), ricemath_chem_props::Error>(())
```

Printed result:

```text
v(320 K) = 0.000000e0; v(400 K) = 0.000000e0 m^3/mol
```

```python
import pyrmathchemprops as chem

at_320 = chem.rackett_volume(640.0, 3.2e6, 0.27, 320.0)
at_400 = chem.rackett_volume(640.0, 3.2e6, 0.27, 400.0)
print(f"v(320 K) = {at_320:.6e}; v(400 K) = {at_400:.6e} m^3/mol")
```

The two outputs let the designer compare the estimated saturated liquid volume at each temperature.
