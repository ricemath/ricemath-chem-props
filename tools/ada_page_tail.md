
## Inverse functions

Instantiate `Ricemath_Chem_Props.Inverse (Long_Float)` as `Inverse`. Supply caller coefficients and a temperature interval. A 64-interval grid checks monotonicity and finds a bracket; bisection finds the temperature.

### Wagner_Temperature

**Call:** `Inverse.Wagner_Temperature (Coef, Tc, Pc, P, T_Lo, T_Hi)`. The coefficient array has 4 entries.

**Units:** The result and temperature bounds are in K. `P` uses the same pressure unit as `Pc`; `Tc` is in K.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Critical temperature and pressure and the target pressure must be positive and finite; `T_Hi <= Tc`. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Wagner_Temperature (Coef, Tc, Pc, P, T_Lo, T_Hi);
```

### Wagner36_Temperature

**Call:** `Inverse.Wagner36_Temperature (Coef, Tc, Pc, P, T_Lo, T_Hi)`. The coefficient array has 4 entries.

**Units:** The result and temperature bounds are in K. `P` uses the same pressure unit as `Pc`; `Tc` is in K.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Critical temperature and pressure and the target pressure must be positive and finite; `T_Hi <= Tc`. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Wagner36_Temperature (Coef, Tc, Pc, P, T_Lo, T_Hi);
```

### Dippr_100_Temperature

**Call:** `Inverse.Dippr_100_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 5 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_100_Temperature (C, Y, T_Lo, T_Hi);
```

### Dippr_101_Temperature

**Call:** `Inverse.Dippr_101_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 5 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_101_Temperature (C, Y, T_Lo, T_Hi);
```

### Dippr_102_Temperature

**Call:** `Inverse.Dippr_102_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 4 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_102_Temperature (C, Y, T_Lo, T_Hi);
```

### Dippr_104_Temperature

**Call:** `Inverse.Dippr_104_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 5 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_104_Temperature (C, Y, T_Lo, T_Hi);
```

### Dippr_105_Temperature

**Call:** `Inverse.Dippr_105_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 4 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_105_Temperature (C, Y, T_Lo, T_Hi);
```

### Dippr_106_Temperature

**Call:** `Inverse.Dippr_106_Temperature (C, Tc, Y, T_Lo, T_Hi)`. The coefficient array has 5 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. `Tc` must be positive and finite and `T_Hi <= Tc`. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_106_Temperature (C, Tc, Y, T_Lo, T_Hi);
```

### Dippr_107_Temperature

**Call:** `Inverse.Dippr_107_Temperature (C, Y, T_Lo, T_Hi)`. The coefficient array has 5 entries.

**Units:** The result and temperature bounds are in K. `Y` uses the output unit of the corresponding forward DIPPR form; the coefficients use that form's units.

**Errors:** `Invalid_Input` for nonfinite coefficients or target, nonpositive or nonfinite bounds, or `T_Lo >= T_Hi`. Forward-form input rules also apply. `No_Value` for a range that fails the grid monotonicity check, an unreachable target, or an unrepresentable result.

**Example:** With caller coefficients and bounds in scope:

```ada
R : constant Inverse.Result := Inverse.Dippr_107_Temperature (C, Y, T_Lo, T_Hi);
```

## Simple mixture rules

Instantiate `Ricemath_Chem_Props.Mixture (Long_Float)` as `Mixture`. Supply caller component values; no property table is included.

### Kay_Tc

**Call:** `Mixture.Kay_Tc (X, Tc)`.

**Units:** Critical temperature in K.

**Errors:** `Invalid_Input` for a violated input rule. Fractions must be nonempty, finite, nonnegative, and sum to one within 1e-9. Component temperatures must be positive and finite; the vectors must have equal lengths. `No_Value` for an unrepresentable result.

**Example:** With caller inputs in scope:

```ada
R : constant Mixture.Result := Mixture.Kay_Tc (X, Tc);
```

### Kay_Pc

**Call:** `Mixture.Kay_Pc (X, Pc)`.

**Units:** The pressure unit of the component values.

**Errors:** `Invalid_Input` for a violated input rule. Fractions must be nonempty, finite, nonnegative, and sum to one within 1e-9. Component pressures must be positive and finite; the vectors must have equal lengths. `No_Value` for an unrepresentable result.

**Example:** With caller inputs in scope:

```ada
R : constant Mixture.Result := Mixture.Kay_Pc (X, Pc);
```

### Kay_Omega

**Call:** `Mixture.Kay_Omega (X, Omega)`.

**Units:** Dimensionless acentric factor.

**Errors:** `Invalid_Input` for a violated input rule. Fractions must be nonempty, finite, nonnegative, and sum to one within 1e-9. Component acentric factors must be finite; the vectors must have equal lengths. `No_Value` for an unrepresentable result.

**Example:** With caller inputs in scope:

```ada
R : constant Mixture.Result := Mixture.Kay_Omega (X, Omega);
```

### Lorentz_Sigma

**Call:** `Mixture.Lorentz_Sigma (Sigma_I, Sigma_J)`.

**Units:** The length unit of the two component diameters.

**Errors:** `Invalid_Input` for a violated input rule. Both diameters must be positive and finite. `No_Value` for an unrepresentable result.

**Example:** With caller inputs in scope:

```ada
R : constant Mixture.Result := Mixture.Lorentz_Sigma (Sigma_I, Sigma_J);
```

### Berthelot_Epsilon

**Call:** `Mixture.Berthelot_Epsilon (Eps_I, Eps_J, K_Ij)`.

**Units:** The energy unit of the component epsilon values.

**Errors:** `Invalid_Input` for a violated input rule. Epsilon values must be finite and nonnegative; K_Ij must be finite and less than one. `No_Value` for an unrepresentable result.

**Example:** With caller inputs in scope:

```ada
R : constant Mixture.Result := Mixture.Berthelot_Epsilon (Eps_I, Eps_J, K_Ij);
```

## Numbers with an uncertainty

Some numbers come from a measurement. A measured number is a `Measured` record: a `Value` and a `Std_Dev`. A `Std_Dev` of 0.0 is an exact number. Plain calls do not change: the same signatures, the same result types, the same result bits and the same errors. This part adds a second call under the same name. At present `Antoine_Pressure` and `Antoine_Temperature` have it. The other functions are still plain only. The Rust crate names the measured forms antoine_pressure_u, antoine_pressure_propagate, antoine_temperature_u and antoine_temperature_propagate; in Ada they are these overloads, and the gradient is in the result.

Both calls side by side, with the plain call first:

```ada
Plain : constant Vapor.Result :=
  Vapor.Antoine_Pressure (5.0, 1200.0, -40.0, 350.0);

Meas : constant Vapor.U.Propagated :=
  Vapor.Antoine_Pressure
    (Vapor.U.Measured'(5.0, 0.01), Vapor.U.Measured'(1200.0, 5.0),
     Vapor.U.Measured'(-40.0, 0.5), Vapor.U.Measured'(350.0, 0.5));
```

Give the measured numbers in the same order as the plain arguments. An optional last argument, `R`, is a correlation matrix (`Vapor.U.Matrix_Access`); without it the inputs are independent. The variance of the output is the sum over i and j of `g(i) g(j) u(i) u(j) r(i,j)`, with `g` the gradient. `Meas.Gradient` holds `g`, one entry for each input.

`Meas.Result` is an output. `Vapor.U.Value` and `Vapor.U.Std_Dev` read it. `Vapor.U.Available` tells if it has a value. `Vapor.U.Note_Of` gives its note, and `Vapor.U.Image` writes the note as text: an empty text, `near_limit: t` (the nominal input is valid, but its range is within two standard deviations; the result is complete) or `unavailable: <reason>`. Reading `Value` or `Std_Dev` of an unavailable output raises `Vapor.U.Unavailable_Value`.

An invalid `Std_Dev` (negative, infinite or not a number), a bad correlation matrix and every error of the plain call raise `Vapor.U.Uncertain_Error`. For a bad `Std_Dev` the message names `std_dev`. Otherwise the message is the plain message.

### antoine_pressure_u

**In plain words:** The same calculation as [`antoine_pressure`](#antoine_pressure), for numbers that come with an uncertainty.

**Call:** `Vapor.Antoine_Pressure (A, B, C, T)` with four `Vapor.U.Measured` values.

### antoine_pressure_propagate

**In plain words:** The lower-level form of [`antoine_pressure_u`](#antoine_pressure_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### antoine_temperature_u

**In plain words:** The same calculation as [`antoine_temperature`](#antoine_temperature), for numbers that come with an uncertainty.

**Call:** `Vapor.Antoine_Temperature (A, B, C, P)` with four `Vapor.U.Measured` values.

### antoine_temperature_propagate

**In plain words:** The lower-level form of [`antoine_temperature_u`](#antoine_temperature_u). It takes arrays and gives the gradient too.

**Call:** the same overload with its last argument `R`; the gradient is `Gradient` of the result.

### Measured forms of the group, density and Joback functions

**In plain words:** These functions also take `U.Measured` values (a value and a standard deviation) in the same order as the plain call, with an optional last argument `R`. Each returns a `U.Propagated`: the value, the standard deviation, the gradient and the note. The value has the same bits as the plain result.

**Call:** `Constantinou_Gani.Cg_Tc`, `Cg_Pc`, `Cg_Vc`, `Cg_Tb`, `Cg_Tm`, `Cg_Omega`; `Density.Rackett_Volume`, `Rackett_Volume_Ref`, `Costald_Volume`; `Joback.Joback_Tb`, `Joback_Tm`, `Joback_Tc`, `Joback_Pc`, `Joback_Vc`, `Joback_Hf`, `Joback_Gf`, `Joback_Hvap`, `Joback_Hfus`; `Lydersen.Lydersen_Tc`, `Lydersen_Pc`, `Lydersen_Vc`; `Mixture.Lorentz_Sigma`, `Berthelot_Epsilon`; `Transport.Letsou_Stiel_Viscosity`, `Chapman_Enskog_Viscosity`, `Sato_Riedel_Conductivity`, `Eucken_Conductivity`, `Eucken_Modified_Conductivity`; `Vaporization.Watson_Enthalpy`, `Pitzer_Enthalpy`, `Riedel_Enthalpy`, `Chen_Enthalpy`; `Vapor_Cs.Lee_Kesler_Pressure`, `Ambrose_Walton_Pressure`, `Acentric_Factor`, `Lee_Kesler_Acentric`; `Loader.Record_Eval` (one measured `T`; the gradient is the slope in `T`). Each package has its own `U` package. Every function of the C header that has a `_u` or `_propagate` form now has a `Measured` overload in Ada.
