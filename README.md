# ricemath-chem-props

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#vb)

This library works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
A process engineer needs these numbers to size a pump, a boiler or a distillation column.
A student needs them to check a hand calculation.
The library does not hold a table of chemicals. You bring your own numbers for the chemical, and the library does the maths.
For example, you know the three Antoine numbers of a liquid and its temperature. You call `antoine_pressure`, and it tells you the pressure of the vapor above the liquid at that temperature.
The library has the same functions in many languages, and the answers are the same.

The crate has these features:

- `no_std` (disable the default `std` feature).
- No allocation in the correlations.
- No unsafe code.
- `f32` and `f64` inputs and results.
- The same bits on every platform: all transcendental functions use `libm`.
- Compounds use names, InChIKeys and PubChem CIDs as keys.

It uses the Antoine, Wagner, DIPPR, NASA, Shomate and group-contribution methods. It gives vapor pressure (Pa), heat capacity (J/(mol K)), liquid molar volume (m³/mol) and transport properties. You supply all coefficients and group contributions; the crate embeds no property data.

## Install

```sh
cargo add ricemath-chem-props
```

Or put this line under `[dependencies]` in your Cargo.toml:

```toml
ricemath-chem-props = "0.1"
```

- Release 0.1.2 is the newest on crates.io. Releases 0.1.0 and 0.1.1 came first.
- The crate needs Rust 1.85 or newer (edition 2024).
- It works on every platform that Rust supports, because it has no system calls and no allocation.
- For `no_std`, use `ricemath-chem-props = { version = "0.1", default-features = false }`.

For the batch functions, enable `simd` with
`ricemath-chem-props = { version = "0.1", features = ["simd"] }`.
The feature is off by default. It selects AVX2 on supported x86-64 processors
with `std`, or NEON on ARM64. Other targets use the scalar kernel.
It can speed up `dippr_100_batch`, `nasa7_cp_r_batch`, and `shomate_cp_batch`.
Each result has the same bits as the scalar function, for both `f32` and `f64`.
See the [measured batch timings](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/benchmarks.md) for speed and limits.

Import line:

```rust
use ricemath_chem_props::{Error, antoine_pressure};
```

The same functions exist in these other languages. The top of this page links to each language page:

- Python: package `pyrmathchemprops` on PyPI (release 0.1.1). See [docs/python.md](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/python.md).
- JavaScript: package `@ricemath/chem-props` on npm (release 0.1.1). See [docs/wasm.md](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/wasm.md).
- Go: not released yet, so `go get` does not work. Build from a checkout of the repository. See [docs/go.md](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/go.md).
- Perl: install with `cpanm Math::RiceMath::ChemProps`. See [docs/perl.md](docs/perl.md).
- C (123 functions: a `double` and an `_f32` entry point for each of 60 functions, plus three error and version helpers), Perl, MATLAB and Octave, and Excel are in this repository only, in no package registry. Build them from a checkout. See [docs/c-api.md](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md), [docs/perl.md](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md), [docs/matlab.md](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md), [docs/excel.md](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) and [docs/excel-xll.md](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel-xll.md).

## Quick start

This program gets a result. It calculates an Antoine vapor pressure and then the saturation temperature. The pressure and temperature units are the units of the coefficients. The coefficients are invented test numbers and describe no fluid.

```rust
use ricemath_chem_props::{
    Error, antoine_pressure, antoine_temperature,
};

fn main() -> Result<(), Error> {
    // Invented test coefficients, not property data;
    // choose consistent units.
    let pressure = antoine_pressure(4.5_f64, 1500.0, -60.0, 400.0)?;
    let temperature =
        antoine_temperature(4.5_f64, 1500.0, -60.0, pressure)?;
    println!("pressure = {pressure}");
    println!("temperature = {temperature}");
    Ok(())
}
```

Printed result:

```text
pressure = 1.2252798573828638
temperature = 400
```

This program shows an error. The sum `t + c` must be above 0, so the call gives `Error::InvalidInput`.

```rust
use ricemath_chem_props::{Error, antoine_pressure};

fn main() {
    // t + c = 50 - 60 is below 0, so the call fails.
    match antoine_pressure(4.5_f64, 1500.0, -60.0, 50.0) {
        Ok(pressure) => println!("pressure = {pressure}"),
        Err(Error::InvalidInput { name, reason }) => {
            println!("bad input {name}: {reason}")
        }
        Err(other) => println!("error: {other}"),
    }
}
```

Printed result:

```text
bad input t: t + c must be greater than 0
```

## Functions

Temperatures are in K and pressures in Pa unless stated otherwise. `tc`, `pc` and `tb` are the critical temperature, the critical pressure and the normal boiling temperature. `omega` and compressibility factors have no unit. Group sums use the unit of each method; the crate has no contribution tables.

Guides by task:

- [Compute vapor pressure and saturation temperature](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/vapor-pressure-and-saturation-temperature.md): Antoine, Wagner, Lee-Kesler, Ambrose-Walton, and acentric factors.
- [Evaluate DIPPR equation forms](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/dippr-equation-forms.md): caller coefficients for forms 100, 101, 102, 104, 105, 106, and 107.
- [Compute ideal-gas heat capacity, enthalpy, and entropy](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/ideal-gas-heat-capacity-enthalpy-entropy.md): NASA 7-term, NASA 9-term, and Shomate.
- [Estimate saturated liquid molar volume](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/saturated-liquid-molar-volume.md): Rackett, Spencer-Danner, and COSTALD.
- [Estimate viscosity and thermal conductivity](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/viscosity-and-thermal-conductivity.md): Letsou-Stiel, Chapman-Enskog, Sato-Riedel, and Eucken.
- [Estimate enthalpy of vaporization](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/enthalpy-of-vaporization.md): Watson, Pitzer, Riedel, and Chen.
- [Estimate properties from group contributions](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/properties-from-group-contributions.md): Joback-Reid, Lydersen, and Constantinou-Gani.
- [Load and evaluate caller coefficients](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/load-and-evaluate-caller-coefficients.md): borrowed text records with temperature bounds.

See also the [guide index and “Which function do I need?” map](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/index.md).

Index of the functions:

**Vapor pressure and boiling**

- [`antoine_pressure`](#antoine_pressure): The vapor pressure, in the pressure unit of your numbers
- [`antoine_pressure_u`](#antoine_pressure_u): `antoine_pressure` for numbers with an uncertainty
- [`antoine_pressure_propagate`](#antoine_pressure_propagate): `antoine_pressure_u` with arrays and the gradient
- [`antoine_temperature`](#antoine_temperature): The temperature, in the unit of your numbers
- [`antoine_temperature_u`](#antoine_temperature_u): `antoine_temperature` for numbers with an uncertainty
- [`antoine_temperature_propagate`](#antoine_temperature_propagate): `antoine_temperature_u` with arrays and the gradient
- [`wagner_pressure`](#wagner_pressure): The vapor pressure, in the unit of `pc`
- [`wagner36_pressure`](#wagner36_pressure): The vapor pressure, in the unit of `pc`
- [`lee_kesler_pressure`](#lee_kesler_pressure): The vapor pressure in Pa
- [`lee_kesler_pressure_u`](#lee_kesler_pressure_u): `lee_kesler_pressure` for numbers with an uncertainty
- [`lee_kesler_pressure_propagate`](#lee_kesler_pressure_propagate): `lee_kesler_pressure_u` with arrays and the gradient
- [`ambrose_walton_pressure`](#ambrose_walton_pressure): The vapor pressure in Pa
- [`ambrose_walton_pressure_u`](#ambrose_walton_pressure_u): `ambrose_walton_pressure` for numbers with an uncertainty
- [`ambrose_walton_pressure_propagate`](#ambrose_walton_pressure_propagate): `ambrose_walton_pressure_u` with arrays and the gradient
- [`acentric_factor`](#acentric_factor): The acentric factor
- [`acentric_factor_u`](#acentric_factor_u): `acentric_factor` for numbers with an uncertainty
- [`acentric_factor_propagate`](#acentric_factor_propagate): `acentric_factor_u` with arrays and the gradient
- [`lee_kesler_acentric`](#lee_kesler_acentric): The acentric factor
- [`lee_kesler_acentric_u`](#lee_kesler_acentric_u): `lee_kesler_acentric` for numbers with an uncertainty
- [`lee_kesler_acentric_propagate`](#lee_kesler_acentric_propagate): `lee_kesler_acentric_u` with arrays and the gradient

**Liquid volume**

- [`rackett_volume`](#rackett_volume): The molar volume in m³/mol
- [`rackett_volume_ref`](#rackett_volume_ref): The molar volume at `t` in m³/mol
- [`costald_volume`](#costald_volume): The molar volume in m³/mol

**Enthalpy of vaporization**

- [`watson_enthalpy`](#watson_enthalpy): The enthalpy of vaporization at `t`, in the unit of `h_ref`
- [`watson_enthalpy_u`](#watson_enthalpy_u): `watson_enthalpy` for numbers with an uncertainty
- [`watson_enthalpy_propagate`](#watson_enthalpy_propagate): `watson_enthalpy_u` with arrays and the gradient
- [`pitzer_enthalpy`](#pitzer_enthalpy): The enthalpy of vaporization in J/mol
- [`pitzer_enthalpy_u`](#pitzer_enthalpy_u): `pitzer_enthalpy` for numbers with an uncertainty
- [`pitzer_enthalpy_propagate`](#pitzer_enthalpy_propagate): `pitzer_enthalpy_u` with arrays and the gradient
- [`riedel_enthalpy`](#riedel_enthalpy): The enthalpy of vaporization at `tb` in J/mol
- [`riedel_enthalpy_u`](#riedel_enthalpy_u): `riedel_enthalpy` for numbers with an uncertainty
- [`riedel_enthalpy_propagate`](#riedel_enthalpy_propagate): `riedel_enthalpy_u` with arrays and the gradient
- [`chen_enthalpy`](#chen_enthalpy): The enthalpy of vaporization at `tb` in J/mol
- [`chen_enthalpy_u`](#chen_enthalpy_u): `chen_enthalpy` for numbers with an uncertainty
- [`chen_enthalpy_propagate`](#chen_enthalpy_propagate): `chen_enthalpy_u` with arrays and the gradient

**DIPPR equation forms**

- [`dippr_100`](#dippr_100): The property, in the unit of your coefficients
- [`dippr_101`](#dippr_101): The property, in the unit of your coefficients
- [`dippr_102`](#dippr_102): The property, in the unit of your coefficients
- [`dippr_104`](#dippr_104): The property, in the unit of your coefficients
- [`dippr_105`](#dippr_105): The property, in the unit of your coefficients
- [`dippr_106`](#dippr_106): The property, in the unit of your coefficients
- [`dippr_107`](#dippr_107): The property, in the unit of your coefficients

**Ideal-gas heat capacity, enthalpy and entropy**

- [`nasa7_cp_r`](#nasa7_cp_r): `cp / R`
- [`nasa7_h_rt`](#nasa7_h_rt): `h / (R t)`
- [`nasa7_s_r`](#nasa7_s_r): `s / R`
- [`nasa9_cp_r`](#nasa9_cp_r): `cp / R`
- [`nasa9_h_rt`](#nasa9_h_rt): `h / (R t)`
- [`nasa9_s_r`](#nasa9_s_r): `s / R`
- [`shomate_cp`](#shomate_cp): The heat capacity in J/(mol K)
- [`shomate_enthalpy`](#shomate_enthalpy): The enthalpy change from 298
- [`shomate_entropy`](#shomate_entropy): The entropy in J/(mol K)

**Viscosity and thermal conductivity**

- [`letsou_stiel_viscosity`](#letsou_stiel_viscosity): The viscosity in Pa s
- [`chapman_enskog_viscosity`](#chapman_enskog_viscosity): The viscosity in Pa s
- [`sato_riedel_conductivity`](#sato_riedel_conductivity): The thermal conductivity in W/(m K)
- [`eucken_conductivity`](#eucken_conductivity): The thermal conductivity in W/(m K)
- [`eucken_conductivity_u`](#eucken_conductivity_u): `eucken_conductivity` for numbers with an uncertainty
- [`eucken_conductivity_propagate`](#eucken_conductivity_propagate): `eucken_conductivity_u` with arrays and the gradient
- [`eucken_modified_conductivity`](#eucken_modified_conductivity): The thermal conductivity in W/(m K)
- [`eucken_modified_conductivity_u`](#eucken_modified_conductivity_u): `eucken_modified_conductivity` for numbers with an uncertainty
- [`eucken_modified_conductivity_propagate`](#eucken_modified_conductivity_propagate): `eucken_modified_conductivity_u` with arrays and the gradient

**Group contributions**

- [`group_sum`](#group_sum): The sum of each count times its amount
- [`joback_tb`](#joback_tb): The normal boiling point in K
- [`joback_tm`](#joback_tm): The melting point in K
- [`joback_tc`](#joback_tc): The critical temperature in K
- [`joback_pc`](#joback_pc): The critical pressure in Pa
- [`joback_vc`](#joback_vc): The critical volume in m³/mol
- [`joback_hf`](#joback_hf): The enthalpy of formation in J/mol
- [`joback_gf`](#joback_gf): The Gibbs energy of formation in J/mol
- [`joback_hvap`](#joback_hvap): The enthalpy of vaporization in J/mol
- [`joback_hfus`](#joback_hfus): The enthalpy of fusion in J/mol
- [`joback_cp`](#joback_cp): The heat capacity in J/(mol K)
- [`joback_viscosity`](#joback_viscosity): The viscosity in Pa s
- [`lydersen_tc`](#lydersen_tc): The critical temperature in K
- [`lydersen_pc`](#lydersen_pc): The critical pressure in Pa
- [`lydersen_vc`](#lydersen_vc): The critical volume in m³/mol
- [`cg_tc`](#cg_tc): The critical temperature in K
- [`cg_pc`](#cg_pc): The critical pressure in Pa
- [`cg_vc`](#cg_vc): The critical volume in m³/mol
- [`cg_tb`](#cg_tb): The normal boiling point in K
- [`cg_tm`](#cg_tm): The melting point in K
- [`cg_omega`](#cg_omega): The acentric factor

**Coefficient loader**

- [`parse_record`](#parse_record): A record, or nothing for an empty line or a line that starts with `#`
- [`record_eval`](#record_eval): The property, in the unit of the coefficients of the record
- [`record_eval_u`](#record_eval_u): `record_eval` for numbers with an uncertainty
- [`record_eval_propagate`](#record_eval_propagate): `record_eval_u` with arrays and the gradient

**Compound names**

- [`is_inchikey`](#is_inchikey): True when the text has the form of an InChIKey, false when it has not
- [`Compound::new`](#compoundnew): A key that holds the name and the identifiers
- [`dippr_100_batch`](#dippr_100_batch): `dippr_100` for many temperatures in one call
- [`nasa7_cp_r_batch`](#nasa7_cp_r_batch): `nasa7_cp_r` for many temperatures in one call
- [`shomate_cp_batch`](#shomate_cp_batch): `shomate_cp` for many temperatures in one call
- [`batch_kernel`](#batch_kernel): The name of the kernel that the batch functions use
- [`cg_tc_u`](#cg_tc_u): `cg_tc` for numbers with an uncertainty
- [`cg_tc_propagate`](#cg_tc_propagate): `cg_tc_u` with arrays and the gradient
- [`cg_pc_u`](#cg_pc_u): `cg_pc` for numbers with an uncertainty
- [`cg_pc_propagate`](#cg_pc_propagate): `cg_pc_u` with arrays and the gradient
- [`cg_vc_u`](#cg_vc_u): `cg_vc` for numbers with an uncertainty
- [`cg_vc_propagate`](#cg_vc_propagate): `cg_vc_u` with arrays and the gradient
- [`cg_tb_u`](#cg_tb_u): `cg_tb` for numbers with an uncertainty
- [`cg_tb_propagate`](#cg_tb_propagate): `cg_tb_u` with arrays and the gradient
- [`cg_tm_u`](#cg_tm_u): `cg_tm` for numbers with an uncertainty
- [`cg_tm_propagate`](#cg_tm_propagate): `cg_tm_u` with arrays and the gradient
- [`cg_omega_u`](#cg_omega_u): `cg_omega` for numbers with an uncertainty
- [`cg_omega_propagate`](#cg_omega_propagate): `cg_omega_u` with arrays and the gradient
- [`rackett_volume_u`](#rackett_volume_u): `rackett_volume` for numbers with an uncertainty
- [`rackett_volume_propagate`](#rackett_volume_propagate): `rackett_volume_u` with arrays and the gradient
- [`rackett_volume_ref_u`](#rackett_volume_ref_u): `rackett_volume_ref` for numbers with an uncertainty
- [`rackett_volume_ref_propagate`](#rackett_volume_ref_propagate): `rackett_volume_ref_u` with arrays and the gradient
- [`costald_volume_u`](#costald_volume_u): `costald_volume` for numbers with an uncertainty
- [`costald_volume_propagate`](#costald_volume_propagate): `costald_volume_u` with arrays and the gradient
- [`joback_tb_u`](#joback_tb_u): `joback_tb` for numbers with an uncertainty
- [`joback_tb_propagate`](#joback_tb_propagate): `joback_tb_u` with arrays and the gradient
- [`joback_tm_u`](#joback_tm_u): `joback_tm` for numbers with an uncertainty
- [`joback_tm_propagate`](#joback_tm_propagate): `joback_tm_u` with arrays and the gradient
- [`joback_tc_u`](#joback_tc_u): `joback_tc` for numbers with an uncertainty
- [`joback_tc_propagate`](#joback_tc_propagate): `joback_tc_u` with arrays and the gradient
- [`joback_pc_u`](#joback_pc_u): `joback_pc` for numbers with an uncertainty
- [`joback_pc_propagate`](#joback_pc_propagate): `joback_pc_u` with arrays and the gradient
- [`joback_vc_u`](#joback_vc_u): `joback_vc` for numbers with an uncertainty
- [`joback_vc_propagate`](#joback_vc_propagate): `joback_vc_u` with arrays and the gradient
- [`joback_hf_u`](#joback_hf_u): `joback_hf` for numbers with an uncertainty
- [`joback_hf_propagate`](#joback_hf_propagate): `joback_hf_u` with arrays and the gradient
- [`joback_gf_u`](#joback_gf_u): `joback_gf` for numbers with an uncertainty
- [`joback_gf_propagate`](#joback_gf_propagate): `joback_gf_u` with arrays and the gradient
- [`joback_hvap_u`](#joback_hvap_u): `joback_hvap` for numbers with an uncertainty
- [`joback_hvap_propagate`](#joback_hvap_propagate): `joback_hvap_u` with arrays and the gradient
- [`joback_hfus_u`](#joback_hfus_u): `joback_hfus` for numbers with an uncertainty
- [`joback_hfus_propagate`](#joback_hfus_propagate): `joback_hfus_u` with arrays and the gradient
- [`lydersen_tc_u`](#lydersen_tc_u): `lydersen_tc` for numbers with an uncertainty
- [`lydersen_tc_propagate`](#lydersen_tc_propagate): `lydersen_tc_u` with arrays and the gradient
- [`lydersen_pc_u`](#lydersen_pc_u): `lydersen_pc` for numbers with an uncertainty
- [`lydersen_pc_propagate`](#lydersen_pc_propagate): `lydersen_pc_u` with arrays and the gradient
- [`lydersen_vc_u`](#lydersen_vc_u): `lydersen_vc` for numbers with an uncertainty
- [`lydersen_vc_propagate`](#lydersen_vc_propagate): `lydersen_vc_u` with arrays and the gradient
- [`lorentz_sigma_u`](#lorentz_sigma_u): `lorentz_sigma` for numbers with an uncertainty
- [`lorentz_sigma_propagate`](#lorentz_sigma_propagate): `lorentz_sigma_u` with arrays and the gradient
- [`berthelot_epsilon_u`](#berthelot_epsilon_u): `berthelot_epsilon` for numbers with an uncertainty
- [`berthelot_epsilon_propagate`](#berthelot_epsilon_propagate): `berthelot_epsilon_u` with arrays and the gradient
- [`letsou_stiel_viscosity_u`](#letsou_stiel_viscosity_u): `letsou_stiel_viscosity` for numbers with an uncertainty
- [`letsou_stiel_viscosity_propagate`](#letsou_stiel_viscosity_propagate): `letsou_stiel_viscosity_u` with arrays and the gradient
- [`chapman_enskog_viscosity_u`](#chapman_enskog_viscosity_u): `chapman_enskog_viscosity` for numbers with an uncertainty
- [`chapman_enskog_viscosity_propagate`](#chapman_enskog_viscosity_propagate): `chapman_enskog_viscosity_u` with arrays and the gradient
- [`sato_riedel_conductivity_u`](#sato_riedel_conductivity_u): `sato_riedel_conductivity` for numbers with an uncertainty
- [`sato_riedel_conductivity_propagate`](#sato_riedel_conductivity_propagate): `sato_riedel_conductivity_u` with arrays and the gradient

The shared root API also has `Compound`, `Form`, `Record`, `Float`, `Error`, `GAS_CONSTANT`, `INCHIKEY_LEN` and `VERSION`. `GAS_CONSTANT` is 8.31446261815324 J/(mol K). `INCHIKEY_LEN` is 27. `VERSION` is the crate version text.

### `antoine_pressure`

- **In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.
- **Call:**

```rust
pub fn antoine_pressure<T: Float>(
    a: T,
    b: T,
    c: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `a`: type `T`; unit see meaning; meaning: the Antoine numbers; limits: finite; their unit follows your source.
  - `b`: type `T`; unit see meaning; meaning: the Antoine numbers; limits: finite; their unit follows your source.
  - `c`: type `T`; unit see meaning; meaning: the Antoine numbers; limits: finite; their unit follows your source.
  - `t`: type `T`; unit unit of your numbers; meaning: the temperature, in the unit of your numbers; limits: finite, and `t + c` must be above 0.

- **Result:** type `Result<T, Error>`. The vapor pressure, in the pressure unit of your numbers.

- **Errors:**

  - Cause: An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::antoine_pressure;

let r = antoine_pressure(4.5_f64, 1500.0, -60.0, 400.0)?;
println!("{r}");
```

Printed result:

```text
1.2252798573828638
```

- **Method:** The base-10 Antoine equation, `log10(p) = a - b / (t + c)`.

### `antoine_temperature`

- **In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.
- **Call:**

```rust
pub fn antoine_temperature<T: Float>(
    a: T,
    b: T,
    c: T,
    p: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `a`: type `T`; unit see meaning; meaning: the Antoine numbers; limits: finite.
  - `b`: type `T`; unit see meaning; meaning: the Antoine numbers; limits: finite.
  - `c`: type `T`; unit see meaning; meaning: the Antoine numbers; limits: finite.
  - `p`: type `T`; unit unit of your numbers; meaning: the pressure, in the unit of your numbers; limits: finite, above 0.

- **Result:** type `Result<T, Error>`. The temperature, in the unit of your numbers.

- **Errors:**

  - Cause: An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::antoine_temperature;

let r = antoine_temperature(4.5_f64, 1500.0, -60.0, 1000.0)?;
println!("{r}");
```

Printed result:

```text
1060
```

- **Method:** The Antoine equation solved for the temperature, `t = b / (a - log10(p)) - c`.

### `wagner_pressure`

- **In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.
- **Call:**

```rust
pub fn wagner_pressure<T: Float>(
    coef: &[T; 4],
    tc: T,
    pc: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `coef`: type `&[T; 4]`; unit none; meaning: four Wagner numbers `[A, B, C, D]`; limits: finite, no unit.
  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: finite, above 0.
  - `pc`: type `T`; unit see meaning; meaning: critical pressure; limits: finite, above 0.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: finite, above 0, not above `tc`.

- **Result:** type `Result<T, Error>`. The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`.

- **Errors:**

  - Cause: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::wagner_pressure;

let r = wagner_pressure(
    &[-7.8_f64, 1.8, -2.6, -2.2],
    650.0,
    2.2e7,
    500.0,
)?;
println!("{r}");
```

Printed result:

```text
2514588.259586315
```

- **Method:** The Wagner equation with the powers 1, 1.5, 2.5 and 5 of the distance from the critical point.

### `wagner36_pressure`

- **In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.
- **Call:**

```rust
pub fn wagner36_pressure<T: Float>(
    coef: &[T; 4],
    tc: T,
    pc: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `coef`: type `&[T; 4]`; unit none; meaning: four Wagner numbers `[A, B, C, D]`; limits: finite, no unit.
  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: finite, above 0.
  - `pc`: type `T`; unit see meaning; meaning: critical pressure; limits: finite, above 0.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: finite, above 0, not above `tc`.

- **Result:** type `Result<T, Error>`. The vapor pressure, in the unit of `pc`.

- **Errors:**

  - Cause: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::wagner36_pressure;

let r = wagner36_pressure(
    &[-7.8_f64, 1.8, -2.6, -2.2],
    650.0,
    2.2e7,
    500.0,
)?;
println!("{r}");
```

Printed result:

```text
2633936.9103804496
```

- **Method:** The Wagner equation with the powers 1, 1.5, 3 and 6 of the distance from the critical point.

### `lee_kesler_pressure`

- **In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.
- **Call:**

```rust
pub fn lee_kesler_pressure<T: Float>(
    tc: T,
    pc: T,
    omega: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `pc`: type `T`; unit Pa; meaning: critical pressure in Pa; limits: above 0.
  - `omega`: type `T`; unit see meaning; meaning: acentric factor; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0, not above `tc`.

- **Result:** type `Result<T, Error>`. The vapor pressure in Pa.

- **Errors:**

  - Cause: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::lee_kesler_pressure;

let r = lee_kesler_pressure(650.0_f64, 2.2e7, 0.3, 500.0)?;
println!("{r}");
```

Printed result:

```text
2747824.7456518738
```

- **Method:** The Lee-Kesler corresponding-states equation, with the reduced temperature and the acentric factor.

### `ambrose_walton_pressure`

- **In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.
- **Call:**

```rust
pub fn ambrose_walton_pressure<T: Float>(
    tc: T,
    pc: T,
    omega: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `pc`: type `T`; unit Pa; meaning: critical pressure in Pa; limits: above 0.
  - `omega`: type `T`; unit see meaning; meaning: acentric factor; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0, not above `tc`.

- **Result:** type `Result<T, Error>`. The vapor pressure in Pa.

- **Errors:**

  - Cause: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::ambrose_walton_pressure;

let r = ambrose_walton_pressure(650.0_f64, 2.2e7, 0.3, 500.0)?;
println!("{r}");
```

Printed result:

```text
2731780.7846008553
```

- **Method:** The Ambrose-Walton corresponding-states equation.

### `acentric_factor`

- **In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.
- **Call:**

```rust
pub fn acentric_factor<T: Float>(pc: T, psat: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `pc`: type `T`; unit see meaning; meaning: critical pressure; limits: above 0.
  - `psat`: type `T`; unit see meaning; meaning: vapor pressure at `t = 0.7 tc`, in the same unit as `pc`; limits: above 0.

- **Result:** type `Result<T, Error>`. The acentric factor. It has no unit.

- **Errors:**

  - Cause: `pc` or `psat` is not finite or is 0 or less.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::acentric_factor;

let r = acentric_factor(2.2e7_f64, 1.0e6)?;
println!("{r}");
```

Printed result:

```text
0.34242268082220617
```

- **Method:** The definition, `omega = -log10(psat / pc) - 1`.

### `lee_kesler_acentric`

- **In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.
- **Call:**

```rust
pub fn lee_kesler_acentric<T: Float>(
    tc: T,
    pc: T,
    tb: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `pc`: type `T`; unit Pa; meaning: critical pressure in Pa; limits: above 0.
  - `tb`: type `T`; unit K; meaning: normal boiling point in K; limits: above 0, below `tc`.

- **Result:** type `Result<T, Error>`. The acentric factor. It has no unit.

- **Errors:**

  - Cause: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::lee_kesler_acentric;

let r = lee_kesler_acentric(650.0_f64, 2.2e7, 450.0)?;
println!("{r}");
```

Printed result:

```text
1.2444649884279024
```

- **Method:** The Lee-Kesler equation solved for the acentric factor at the normal boiling point.

### `rackett_volume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.
- **Call:**

```rust
pub fn rackett_volume<T: Float>(
    tc: T,
    pc: T,
    zra: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `pc`: type `T`; unit Pa; meaning: critical pressure in Pa; limits: above 0.
  - `zra`: type `T`; unit none; meaning: the Rackett factor; limits: above 0, no unit.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0, not above `tc`.

- **Result:** type `Result<T, Error>`. The molar volume in m³/mol.

- **Errors:**

  - Cause: An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::rackett_volume;

let r = rackett_volume(650.0_f64, 2.2e7, 0.25, 400.0)?;
println!("{r}");
```

Printed result:

```text
0.000021381730476660867
```

- **Method:** The Spencer-Danner form of the Rackett equation.

### `rackett_volume_ref`

- **In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.
- **Call:**

```rust
pub fn rackett_volume_ref<T: Float>(
    tc: T,
    zra: T,
    t_ref: T,
    v_ref: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `zra`: type `T`; unit see meaning; meaning: the Rackett factor; limits: above 0.
  - `t_ref`: type `T`; unit K; meaning: the known temperature in K; limits: above 0, not above `tc`.
  - `v_ref`: type `T`; unit m³/mol; meaning: the volume at `t_ref` in m³/mol; limits: above 0.
  - `t`: type `T`; unit K; meaning: new temperature in K; limits: above 0, not above `tc`.

- **Result:** type `Result<T, Error>`. The molar volume at `t` in m³/mol.

- **Errors:**

  - Cause: An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::rackett_volume_ref;

let r = rackett_volume_ref(650.0_f64, 0.25, 300.0, 1.8e-5, 400.0)?;
println!("{r}");
```

Printed result:

```text
0.00002002214427020135
```

- **Method:** The Rackett equation, scaled by the known volume at the reference temperature.

### `costald_volume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.
- **Call:**

```rust
pub fn costald_volume<T: Float>(
    tc: T,
    v_star: T,
    omega: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `v_star`: type `T`; unit m³/mol; meaning: the characteristic volume in m³/mol; limits: above 0.
  - `omega`: type `T`; unit see meaning; meaning: acentric factor; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K (above 0). The ratio `t / tc` must be from 0.25 to 0.95; limits: none stated.

- **Result:** type `Result<T, Error>`. The molar volume in m³/mol.

- **Errors:**

  - Cause: An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::costald_volume;

let r = costald_volume(650.0_f64, 1.5e-4, 0.3, 400.0)?;
println!("{r}");
```

Printed result:

```text
0.00005457075132762478
```

- **Method:** The COSTALD equation of Hankinson and Thomson.

### `watson_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.
- **Call:**

```rust
pub fn watson_enthalpy<T: Float>(
    tc: T,
    t_ref: T,
    h_ref: T,
    n: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `t_ref`: type `T`; unit K; meaning: the known temperature in K; limits: above 0, below `tc`.
  - `h_ref`: type `T`; unit J/mol; meaning: the heat at `t_ref` in J/mol; limits: above 0.
  - `n`: type `T`; unit see meaning; meaning: the Watson exponent; limits: above 0; 0.38 is common.
  - `t`: type `T`; unit K; meaning: new temperature in K; limits: above 0, not above `tc`.

- **Result:** type `Result<T, Error>`. The enthalpy of vaporization at `t`, in the unit of `h_ref`.

- **Errors:**

  - Cause: An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::watson_enthalpy;

let r = watson_enthalpy(650.0_f64, 373.0, 40000.0, 0.38, 450.0)?;
println!("{r}");
```

Printed result:

```text
35343.46116267527
```

- **Method:** The Watson scaling law, `h = h_ref ((tc - t) / (tc - t_ref))^n`.

### `pitzer_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.
- **Call:**

```rust
pub fn pitzer_enthalpy<T: Float>(
    tc: T,
    omega: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `omega`: type `T`; unit see meaning; meaning: acentric factor; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0, not above `tc`.

- **Result:** type `Result<T, Error>`. The enthalpy of vaporization in J/mol.

- **Errors:**

  - Cause: An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::pitzer_enthalpy;

let r = pitzer_enthalpy(650.0_f64, 0.3, 400.0)?;
println!("{r}");
```

Printed result:

```text
38765.24531503059
```

- **Method:** The Pitzer corresponding-states equation.

### `riedel_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.
- **Call:**

```rust
pub fn riedel_enthalpy<T: Float>(
    tc: T,
    pc: T,
    tb: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `pc`: type `T`; unit Pa; meaning: critical pressure in Pa; limits: above 0.
  - `tb`: type `T`; unit K; meaning: normal boiling point in K; limits: above 0, below `tc`.

- **Result:** type `Result<T, Error>`. The enthalpy of vaporization at `tb` in J/mol.

- **Errors:**

  - Cause: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::riedel_enthalpy;

let r = riedel_enthalpy(650.0_f64, 2.2e7, 373.0)?;
println!("{r}");
```

Printed result:

```text
41692.877519266505
```

- **Method:** The Riedel equation.

### `chen_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.
- **Call:**

```rust
pub fn chen_enthalpy<T: Float>(tc: T, pc: T, tb: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `pc`: type `T`; unit Pa; meaning: critical pressure in Pa; limits: above 0.
  - `tb`: type `T`; unit K; meaning: normal boiling point in K; limits: above 0, below `tc`.

- **Result:** type `Result<T, Error>`. The enthalpy of vaporization at `tb` in J/mol.

- **Errors:**

  - Cause: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::chen_enthalpy;

let r = chen_enthalpy(650.0_f64, 2.2e7, 373.0)?;
println!("{r}");
```

Printed result:

```text
41953.57270563149
```

- **Method:** The Chen equation.

### `dippr_100`

- **In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.
- **Call:**

```rust
pub fn dippr_100<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `c`: type `&[T; 5]`; unit see meaning; meaning: five coefficients `[A, B, C, D, E]`; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The property, in the unit of your coefficients.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::dippr_100;

let r = dippr_100(&[2.0_f64, 0.5, 0.0, 0.0, 0.0], 300.0)?;
println!("{r}");
```

Printed result:

```text
152
```

- **Method:** DIPPR form 100, `A + B t + C t² + D t³ + E t⁴`.

### `dippr_101`

- **In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.
- **Call:**

```rust
pub fn dippr_101<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `c`: type `&[T; 5]`; unit see meaning; meaning: five coefficients `[A, B, C, D, E]`; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The property, in the unit of your coefficients. It is always above 0.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::dippr_101;

let r = dippr_101(&[70.0_f64, -7000.0, -7.0, 6.0e-6, 2.0], 300.0)?;
println!("{r}");
```

Printed result:

```text
1451.262787108848
```

- **Method:** DIPPR form 101, `exp(A + B / t + C ln t + D t^E)`.

### `dippr_102`

- **In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.
- **Call:**

```rust
pub fn dippr_102<T: Float>(c: &[T; 4], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `c`: type `&[T; 4]`; unit see meaning; meaning: four coefficients `[A, B, C, D]`; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The property, in the unit of your coefficients.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::dippr_102;

let r = dippr_102(&[1.0e-6_f64, 0.9, 100.0, 0.0], 300.0)?;
println!("{r}");
```

Printed result:

```text
0.00012719510338178054
```

- **Method:** DIPPR form 102, `A t^B / (1 + C / t + D / t²)`.

### `dippr_104`

- **In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.
- **Call:**

```rust
pub fn dippr_104<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `c`: type `&[T; 5]`; unit see meaning; meaning: five coefficients `[A, B, C, D, E]`; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The property, in the unit of your coefficients.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::dippr_104;

let r = dippr_104(&[0.1_f64, -100.0, 1.0e6, -1.0e8, 1.0e9], 300.0)?;
println!("{r}");
```

Printed result:

```text
-0.19629629629776965
```

- **Method:** DIPPR form 104, `A + B / t + C / t³ + D / t⁸ + E / t⁹`.

### `dippr_105`

- **In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.
- **Call:**

```rust
pub fn dippr_105<T: Float>(c: &[T; 4], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `c`: type `&[T; 4]`; unit see meaning; meaning: four coefficients `[A, B, C, D]`; limits: finite; `B` and `C` above 0.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0, not above `C`.

- **Result:** type `Result<T, Error>`. The property, in the unit of your coefficients.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::dippr_105;

let r = dippr_105(&[5.0_f64, 0.25, 650.0, 0.28], 400.0)?;
println!("{r}");
```

Printed result:

```text
57.77777048247776
```

- **Method:** DIPPR form 105, `A / B^(1 + (1 - t / C)^D)`.

### `dippr_106`

- **In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.
- **Call:**

```rust
pub fn dippr_106<T: Float>(c: &[T; 5], tc: T, t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `c`: type `&[T; 5]`; unit see meaning; meaning: five coefficients `[A, B, C, D, E]`; limits: finite.
  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: finite, above 0.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0, not above `tc`.

- **Result:** type `Result<T, Error>`. The property, in the unit of your coefficients.

- **Errors:**

  - Cause: A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::dippr_106;

let r = dippr_106(&[1.0e5_f64, 0.38, 0.0, 0.0, 0.0], 650.0, 400.0)?;
println!("{r}");
```

Printed result:

```text
69552.08086337427
```

- **Method:** DIPPR form 106, `A (1 - tr)^(B + C tr + D tr² + E tr³)` with `tr = t / tc`.

### `dippr_107`

- **In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.
- **Call:**

```rust
pub fn dippr_107<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `c`: type `&[T; 5]`; unit see meaning; meaning: five coefficients `[A, B, C, D, E]`; limits: finite; `C` and `E` above 0.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The property, in the unit of your coefficients.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::dippr_107;

let r = dippr_107(&[3.0e4_f64, 8.0e4, 1500.0, 4.0e4, 700.0], 300.0)?;
println!("{r}");
```

Printed result:

```text
38402.86690912984
```

- **Method:** DIPPR form 107, with a `sinh` term and a `cosh` term.

### `nasa7_cp_r`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.
- **Call:**

```rust
pub fn nasa7_cp_r<T: Float>(a: &[T; 7], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `a`: type `&[T; 7]`; unit see meaning; meaning: seven coefficients; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. `cp / R`. It has no unit.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::nasa7_cp_r;

let r = nasa7_cp_r(
    &[3.0_f64, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15, -1000.0, 4.0],
    500.0,
)?;
println!("{r}");
```

Printed result:

```text
3.4761875
```

- **Method:** The NASA 7-term polynomial for heat capacity.

### `nasa7_h_rt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.
- **Call:**

```rust
pub fn nasa7_h_rt<T: Float>(a: &[T; 7], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `a`: type `&[T; 7]`; unit see meaning; meaning: seven coefficients; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. `h / (R t)`. It has no unit.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::nasa7_h_rt;

let r = nasa7_h_rt(
    &[3.0_f64, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15, -1000.0, 4.0],
    500.0,
)?;
println!("{r}");
```

Printed result:

```text
1.2419666666666664
```

- **Method:** The NASA 7-term polynomial for enthalpy.

### `nasa7_s_r`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.
- **Call:**

```rust
pub fn nasa7_s_r<T: Float>(a: &[T; 7], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `a`: type `&[T; 7]`; unit see meaning; meaning: seven coefficients; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. `s / R`. It has no unit.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::nasa7_s_r;

let r = nasa7_s_r(
    &[3.0_f64, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15, -1000.0, 4.0],
    500.0,
)?;
println!("{r}");
```

Printed result:

```text
23.131725336933243
```

- **Method:** The NASA 7-term polynomial for entropy.

### `nasa9_cp_r`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:**

```rust
pub fn nasa9_cp_r<T: Float>(a: &[T; 9], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `a`: type `&[T; 9]`; unit see meaning; meaning: nine coefficients; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. `cp / R`. It has no unit.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::nasa9_cp_r;

let r = nasa9_cp_r(
    &[
        0.0_f64, 0.0, 3.5, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15,
        -1000.0, 4.0,
    ],
    500.0,
)?;
println!("{r}");
```

Printed result:

```text
3.9761875
```

- **Method:** The NASA 9-term polynomial for heat capacity.

### `nasa9_h_rt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.
- **Call:**

```rust
pub fn nasa9_h_rt<T: Float>(a: &[T; 9], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `a`: type `&[T; 9]`; unit see meaning; meaning: nine coefficients; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. `h / (R t)`. It has no unit.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::nasa9_h_rt;

let r = nasa9_h_rt(
    &[
        0.0_f64, 0.0, 3.5, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15,
        -1000.0, 4.0,
    ],
    500.0,
)?;
println!("{r}");
```

Printed result:

```text
1.7419666666666664
```

- **Method:** The NASA 9-term polynomial for enthalpy.

### `nasa9_s_r`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:**

```rust
pub fn nasa9_s_r<T: Float>(a: &[T; 9], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `a`: type `&[T; 9]`; unit see meaning; meaning: nine coefficients; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. `s / R`. It has no unit.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::nasa9_s_r;

let r = nasa9_s_r(
    &[
        0.0_f64, 0.0, 3.5, 1.0e-3, -1.0e-7, 1.0e-11, -1.0e-15,
        -1000.0, 4.0,
    ],
    500.0,
)?;
println!("{r}");
```

Printed result:

```text
26.239029386144338
```

- **Method:** The NASA 9-term polynomial for entropy.

### `shomate_cp`

- **In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.
- **Call:**

```rust
pub fn shomate_cp<T: Float>(c: &[T; 8], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `c`: type `&[T; 8]`; unit see meaning; meaning: eight coefficients `[A, B, C, D, E, F, G, H]`; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The heat capacity in J/(mol K).

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::shomate_cp;

let r = shomate_cp(
    &[30.0_f64, 10.0, 5.0, -1.0, 0.1, -250.0, 200.0, -240.0],
    500.0,
)?;
println!("{r}");
```

Printed result:

```text
36.525
```

- **Method:** The Shomate equation for heat capacity, with `t / 1000` as the variable.

### `shomate_enthalpy`

- **In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.
- **Call:**

```rust
pub fn shomate_enthalpy<T: Float>(c: &[T; 8], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `c`: type `&[T; 8]`; unit see meaning; meaning: eight coefficients; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The enthalpy change from 298.15 K, in kJ/mol.

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::shomate_enthalpy;

let r = shomate_enthalpy(
    &[30.0_f64, 10.0, 5.0, -1.0, 0.1, -250.0, 200.0, -240.0],
    500.0,
)?;
println!("{r}");
```

Printed result:

```text
6.242708333333326
```

- **Method:** The Shomate equation for enthalpy.

### `shomate_entropy`

- **In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.
- **Call:**

```rust
pub fn shomate_entropy<T: Float>(c: &[T; 8], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `c`: type `&[T; 8]`; unit see meaning; meaning: eight coefficients; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The entropy in J/(mol K).

- **Errors:**

  - Cause: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::shomate_entropy;

let r = shomate_entropy(
    &[30.0_f64, 10.0, 5.0, -1.0, 0.1, -250.0, 200.0, -240.0],
    500.0,
)?;
println!("{r}");
```

Printed result:

```text
184.58891791653497
```

- **Method:** The Shomate equation for entropy.

### `letsou_stiel_viscosity`

- **In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.
- **Call:**

```rust
pub fn letsou_stiel_viscosity<T: Float>(
    tc: T,
    pc: T,
    omega: T,
    mw: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `pc`: type `T`; unit Pa; meaning: critical pressure in Pa; limits: above 0.
  - `omega`: type `T`; unit see meaning; meaning: acentric factor; limits: finite.
  - `mw`: type `T`; unit g/mol; meaning: molar mass in g/mol; limits: above 0.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The viscosity in Pa s.

- **Errors:**

  - Cause: An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method).
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::letsou_stiel_viscosity;

let r = letsou_stiel_viscosity(650.0_f64, 2.2e7, 0.3, 100.0, 300.0)?;
println!("{r}");
```

Printed result:

```text
0.0013784442496956742
```

- **Method:** The Letsou-Stiel correlation with the reduced temperature.

### `chapman_enskog_viscosity`

- **In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.
- **Call:**

```rust
pub fn chapman_enskog_viscosity<T: Float>(
    mw: T,
    sigma: T,
    eps_k: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `mw`: type `T`; unit g/mol; meaning: molar mass in g/mol; limits: above 0.
  - `sigma`: type `T`; unit see meaning; meaning: molecule diameter in angstrom; limits: above 0.
  - `eps_k`: type `T`; unit K; meaning: energy ratio ε/k in K; limits: above 0.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The viscosity in Pa s.

- **Errors:**

  - Cause: An input is not finite, an input is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::chapman_enskog_viscosity;

let r = chapman_enskog_viscosity(28.0_f64, 3.7, 90.0, 300.0)?;
println!("{r}");
```

Printed result:

```text
0.00001766459384717864
```

- **Method:** The Chapman-Enskog equation with the collision integral of Neufeld.

### `sato_riedel_conductivity`

- **In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.
- **Call:**

```rust
pub fn sato_riedel_conductivity<T: Float>(
    tc: T,
    tb: T,
    mw: T,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tc`: type `T`; unit K; meaning: critical temperature in K; limits: above 0.
  - `tb`: type `T`; unit K; meaning: normal boiling point in K; limits: above 0, below `tc`.
  - `mw`: type `T`; unit g/mol; meaning: molar mass in g/mol; limits: above 0.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0, not above `tc`.

- **Result:** type `Result<T, Error>`. The thermal conductivity in W/(m K).

- **Errors:**

  - Cause: An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::sato_riedel_conductivity;

let r = sato_riedel_conductivity(650.0_f64, 373.0, 100.0, 300.0)?;
println!("{r}");
```

Printed result:

```text
0.12580965200507702
```

- **Method:** The Sato-Riedel correlation.

### `eucken_conductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
- **Call:**

```rust
pub fn eucken_conductivity<T: Float>(
    mw: T,
    cv: T,
    eta: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `mw`: type `T`; unit g/mol; meaning: molar mass in g/mol; limits: above 0.
  - `cv`: type `T`; unit J/(mol K); meaning: heat capacity at constant volume in J/; limits: mol K) (above 0.
  - `eta`: type `T`; unit Pa s; meaning: viscosity in Pa s; limits: above 0.

- **Result:** type `Result<T, Error>`. The thermal conductivity in W/(m K).

- **Errors:**

  - Cause: An input is not finite, an input is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::eucken_conductivity;

let r = eucken_conductivity(28.0_f64, 20.8, 1.8e-5)?;
println!("{r}");
```

Printed result:

```text
0.025397704858400226
```

- **Method:** The Eucken relation, `k = eta (cv + 2.25 R) / M`.

### `eucken_modified_conductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.
- **Call:**

```rust
pub fn eucken_modified_conductivity<T: Float>(
    mw: T,
    cv: T,
    eta: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `mw`: type `T`; unit g/mol; meaning: molar mass in g/mol; limits: above 0.
  - `cv`: type `T`; unit J/(mol K); meaning: heat capacity at constant volume in J/; limits: mol K) (above 0.
  - `eta`: type `T`; unit Pa s; meaning: viscosity in Pa s; limits: above 0.

- **Result:** type `Result<T, Error>`. The thermal conductivity in W/(m K).

- **Errors:**

  - Cause: An input is not finite, an input is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::eucken_modified_conductivity;

let r = eucken_modified_conductivity(28.0_f64, 20.8, 1.8e-5)?;
println!("{r}");
```

Printed result:

```text
0.02711095639337008
```

- **Method:** The modified Eucken relation, `k = eta (1.32 cv + 1.77 R) / M`.

### `group_sum`

- **In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.
- **Call:**

```rust
pub fn group_sum<T: Float>(
    counts: &[T],
    values: &[T],
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `counts`: type `&[T]`; unit see meaning; meaning: how many groups of each kind; limits: finite, not below 0; fractions are allowed.
  - `values`: type `&[T]`; unit see meaning; meaning: the amount of each kind; limits: finite; the same length as `counts`.

- **Result:** type `Result<T, Error>`. The sum of each count times its amount. An empty list gives 0.

- **Errors:**

  - Cause: A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::group_sum;

let r = group_sum(&[1.0_f64, 2.0], &[10.0, 5.0])?;
println!("{r}");
```

Printed result:

```text
20
```

- **Method:** The sum of `counts[k] * values[k]`, added in order.

### `joback_tb`

- **In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.
- **Call:**

```rust
pub fn joback_tb<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the Joback group sum for boiling point; limits: finite.

- **Result:** type `Result<T, Error>`. The normal boiling point in K.

- **Errors:**

  - Cause: `sum` is not finite, or the result is below 0 or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::joback_tb;

let r = joback_tb(100.0_f64)?;
println!("{r}");
```

Printed result:

```text
298
```

- **Method:** Joback: `198 + sum`.

### `joback_tm`

- **In plain words:** Estimates the melting point of a chemical from the groups in its molecule.
- **Call:**

```rust
pub fn joback_tm<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the Joback group sum for melting point; limits: finite.

- **Result:** type `Result<T, Error>`. The melting point in K.

- **Errors:**

  - Cause: `sum` is not finite, or the result is below 0 or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::joback_tm;

let r = joback_tm(100.0_f64)?;
println!("{r}");
```

Printed result:

```text
222.5
```

- **Method:** Joback: `122.5 + sum`.

### `joback_tc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.
- **Call:**

```rust
pub fn joback_tc<T: Float>(tb: T, sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tb`: type `T`; unit K; meaning: normal boiling point in K; limits: above 0.
  - `sum`: type `T`; unit see meaning; meaning: the Joback group sum for critical temperature; limits: finite.

- **Result:** type `Result<T, Error>`. The critical temperature in K.

- **Errors:**

  - Cause: `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::joback_tc;

let r = joback_tc(400.0_f64, 0.1)?;
println!("{r}");
```

Printed result:

```text
596.5697240865027
```

- **Method:** Joback: `tb / (0.584 + 0.965 sum - sum²)`.

### `joback_pc`

- **In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.
- **Call:**

```rust
pub fn joback_pc<T: Float>(atoms: T, sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `atoms`: type `T`; unit see meaning; meaning: the number of atoms in the molecule; limits: finite, above 0.
  - `sum`: type `T`; unit see meaning; meaning: the Joback group sum for critical pressure; limits: finite.

- **Result:** type `Result<T, Error>`. The critical pressure in Pa.

- **Errors:**

  - Cause: `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::joback_pc;

let r = joback_pc(10.0_f64, 0.02)?;
println!("{r}");
```

Printed result:

```text
6399999.999999997
```

- **Method:** Joback: `1e5 / (0.113 + 0.0032 atoms - sum)²`.

### `joback_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:**

```rust
pub fn joback_vc<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the Joback group sum for critical volume; limits: finite.

- **Result:** type `Result<T, Error>`. The critical volume in m³/mol.

- **Errors:**

  - Cause: `sum` is not finite, or the result is below 0 or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::joback_vc;

let r = joback_vc(100.0_f64)?;
println!("{r}");
```

Printed result:

```text
0.0001175
```

- **Method:** Joback: `(17.5 + sum) * 1e-6`.

### `joback_hf`

- **In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- **Call:**

```rust
pub fn joback_hf<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the Joback group sum for enthalpy of formation; limits: finite.

- **Result:** type `Result<T, Error>`. The enthalpy of formation in J/mol. It can be negative.

- **Errors:**

  - Cause: `sum` is not finite, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::joback_hf;

let r = joback_hf(-100.0_f64)?;
println!("{r}");
```

Printed result:

```text
-31709.999999999993
```

- **Method:** Joback: `(68.29 + sum) * 1e3`.

### `joback_gf`

- **In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.
- **Call:**

```rust
pub fn joback_gf<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the Joback group sum for Gibbs energy; limits: finite.

- **Result:** type `Result<T, Error>`. The Gibbs energy of formation in J/mol. It can be negative.

- **Errors:**

  - Cause: `sum` is not finite, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::joback_gf;

let r = joback_gf(-50.0_f64)?;
println!("{r}");
```

Printed result:

```text
3880.0000000000027
```

- **Method:** Joback: `(53.88 + sum) * 1e3`.

### `joback_hvap`

- **In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- **Call:**

```rust
pub fn joback_hvap<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the Joback group sum for enthalpy of vaporization; limits: finite.

- **Result:** type `Result<T, Error>`. The enthalpy of vaporization in J/mol.

- **Errors:**

  - Cause: `sum` is not finite, or the result is below 0 or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::joback_hvap;

let r = joback_hvap(20.0_f64)?;
println!("{r}");
```

Printed result:

```text
35300
```

- **Method:** Joback: `(15.30 + sum) * 1e3`.

### `joback_hfus`

- **In plain words:** Estimates the heat that melts one mole of a solid at its melting point.
- **Call:**

```rust
pub fn joback_hfus<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the Joback group sum for enthalpy of fusion; limits: finite.

- **Result:** type `Result<T, Error>`. The enthalpy of fusion in J/mol.

- **Errors:**

  - Cause: `sum` is not finite, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::joback_hfus;

let r = joback_hfus(10.0_f64)?;
println!("{r}");
```

Printed result:

```text
9120
```

- **Method:** Joback: `(-0.88 + sum) * 1e3`.

### `joback_cp`

- **In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.
- **Call:**

```rust
pub fn joback_cp<T: Float>(sums: &[T; 4], t: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sums`: type `&[T; 4]`; unit see meaning; meaning: four Joback group sums for the heat-capacity terms; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The heat capacity in J/(mol K).

- **Errors:**

  - Cause: A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::joback_cp;

let r = joback_cp(&[10.0_f64, 0.1, -1.0e-4, 1.0e-7], 300.0)?;
println!("{r}");
```

Printed result:

```text
29.141999999999996
```

- **Method:** Joback: a polynomial of the third degree in the temperature.

### `joback_viscosity`

- **In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.
- **Call:**

```rust
pub fn joback_viscosity<T: Float>(
    mw: T,
    sums: &[T; 2],
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `mw`: type `T`; unit g/mol; meaning: molar mass in g/mol; limits: above 0.
  - `sums`: type `&[T; 2]`; unit see meaning; meaning: two Joback group sums for viscosity; limits: finite.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0.

- **Result:** type `Result<T, Error>`. The viscosity in Pa s.

- **Errors:**

  - Cause: An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::joback_viscosity;

let r = joback_viscosity(100.0_f64, &[500.0, 0.5], 300.0)?;
println!("{r}");
```

Printed result:

```text
0.0016239456887682392
```

- **Method:** Joback: `mw * exp((s0 - 597.82) / t + s1 - 11.202)`.

### `lydersen_tc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.
- **Call:**

```rust
pub fn lydersen_tc<T: Float>(tb: T, sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `tb`: type `T`; unit K; meaning: normal boiling point in K; limits: above 0.
  - `sum`: type `T`; unit see meaning; meaning: the Lydersen group sum; limits: finite.

- **Result:** type `Result<T, Error>`. The critical temperature in K.

- **Errors:**

  - Cause: An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::lydersen_tc;

let r = lydersen_tc(373.0_f64, 0.2)?;
println!("{r}");
```

Printed result:

```text
513.0674002751033
```

- **Method:** Lydersen: `tb / (0.567 + sum - sum²)`.

### `lydersen_pc`

- **In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.
- **Call:**

```rust
pub fn lydersen_pc<T: Float>(mw: T, sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `mw`: type `T`; unit g/mol; meaning: molar mass in g/mol; limits: above 0.
  - `sum`: type `T`; unit see meaning; meaning: the Lydersen group sum; limits: finite.

- **Result:** type `Result<T, Error>`. The critical pressure in Pa.

- **Errors:**

  - Cause: An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::lydersen_pc;

let r = lydersen_pc(100.0_f64, 0.5)?;
println!("{r}");
```

Printed result:

```text
14360119.047619045
```

- **Method:** Lydersen: `101325 mw / (0.34 + sum)²`.

### `lydersen_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:**

```rust
pub fn lydersen_vc<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the Lydersen group sum; limits: finite.

- **Result:** type `Result<T, Error>`. The critical volume in m³/mol.

- **Errors:**

  - Cause: `sum` is not finite, or the result is 0 or less or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::lydersen_vc;

let r = lydersen_vc(0.2_f64)?;
println!("{r}");
```

Printed result:

```text
0.0000402
```

- **Method:** Lydersen: `(40 + sum) * 1e-6`.

### `cg_tc`

- **In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

```rust
pub fn cg_tc<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the group sum; limits: finite, above 0.

- **Result:** type `Result<T, Error>`. The critical temperature in K.

- **Errors:**

  - Cause: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::cg_tc;

let r = cg_tc(5.0_f64)?;
println!("{r}");
```

Printed result:

```text
291.5142702033637
```

- **Method:** Constantinou-Gani: `181.128 ln(sum)`.

### `cg_pc`

- **In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

```rust
pub fn cg_pc<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the group sum; limits: finite.

- **Result:** type `Result<T, Error>`. The critical pressure in Pa.

- **Errors:**

  - Cause: `sum` is not finite, or the result is 0 or less or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::cg_pc;

let r = cg_pc(5.0_f64)?;
println!("{r}");
```

Printed result:

```text
140894.34344895172
```

- **Method:** Constantinou-Gani: `(1 / (sum + 0.10022)² + 1.3705) * 1e5`.

### `cg_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- **Call:**

```rust
pub fn cg_vc<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the group sum; limits: finite.

- **Result:** type `Result<T, Error>`. The critical volume in m³/mol.

- **Errors:**

  - Cause: `sum` is not finite, or the result is 0 or less or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::cg_vc;

let r = cg_vc(5.0_f64)?;
println!("{r}");
```

Printed result:

```text
0.004995650000000001
```

- **Method:** Constantinou-Gani: `(sum - 0.00435) * 1e-3`.

### `cg_tb`

- **In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

```rust
pub fn cg_tb<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the group sum; limits: finite, above 0.

- **Result:** type `Result<T, Error>`. The normal boiling point in K.

- **Errors:**

  - Cause: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::cg_tb;

let r = cg_tb(5.0_f64)?;
println!("{r}");
```

Printed result:

```text
328.9031223471203
```

- **Method:** Constantinou-Gani: `204.359 ln(sum)`.

### `cg_tm`

- **In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

```rust
pub fn cg_tm<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the group sum; limits: finite, above 0.

- **Result:** type `Result<T, Error>`. The melting point in K.

- **Errors:**

  - Cause: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::cg_tm;

let r = cg_tm(5.0_f64)?;
println!("{r}");
```

Printed result:

```text
164.8466781810627
```

- **Method:** Constantinou-Gani: `102.425 ln(sum)`.

### `cg_omega`

- **In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

```rust
pub fn cg_omega<T: Float>(sum: T) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `sum`: type `T`; unit see meaning; meaning: the group sum; limits: finite, above 0.

- **Result:** type `Result<T, Error>`. The acentric factor. It has no unit.

- **Errors:**

  - Cause: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::cg_omega;

let r = cg_omega(5.0_f64)?;
println!("{r}");
```

Printed result:

```text
1.3321731859140113
```

- **Method:** Constantinou-Gani: `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`.

### `parse_record`

- **In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.
- **Call:**

```rust
pub fn parse_record<'a>(
    line: &'a str,
) -> Result<Option<Record<'a>>, Error>;
```

- **Inputs:**

  - `line`: type `&str`; unit see meaning; meaning: text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin`; limits: none stated.

- **Result:** type `Result<Option<Record<'a>>, Error>`. A record, or nothing for an empty line or a line that starts with `#`.

The `Record<'a>` struct has these public fields:

- `compound`: a `Compound` with the name, InChIKey and PubChem CID of the line.
- `property`: `&str`, free text that names the property (for example `psat Pa`).
- `form`: a `Form`, the equation of the coefficients.
- `tmin`, `tmax`: `f64`, the temperature range in K.
- `coefficients`: `[f64; 8]`, the coefficients in `coefficients[..count]`; the rest is 0.
- `count`: `usize`, how many coefficients the line has.

The `Form` enum is `#[non_exhaustive]`. Its variants are `Antoine`, `Wagner25`, `Wagner36`, `Dippr100`, `Dippr101`, `Dippr102`, `Dippr104`, `Dippr105`, `Dippr106`, `Dippr107`, `Nasa7` and `Shomate`.

- **Errors:**

  - Cause: The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - This function gives no other error.

- **Example:**

```rust
use ricemath_chem_props::parse_record;

let record =
    parse_record("example;;;cp;dippr100;200;400;2 0.5 0 0 0")?
        .expect("the line is not blank");
println!(
    "{:?} {} {}",
    record.form, record.count, record.coefficients[0]
);
```

Printed result:

```text
Dippr100 5 2
```

- **Method:** The function splits the line, checks each field in order and keeps the coefficients in the record.

### `record_eval`

- **In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.
- **Call:**

```rust
pub fn record_eval<T: Float>(
    record: &Record<'_>,
    t: T,
) -> Result<T, Error>;
```

  `T` is `f32` or `f64`. The result has the type of the inputs.

- **Inputs:**

  - `record`: type `&Record<'_>`; unit see meaning; meaning: a record from `parse_record`; limits: none stated.
  - `t`: type `T`; unit K; meaning: temperature in K; limits: above 0, from `tmin` to `tmax` of the record.

- **Result:** type `Result<T, Error>`. The property, in the unit of the coefficients of the record.

- **Errors:**

  - Cause: `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - `Error::NoValue { reason }`: the result is not a finite number that the type can hold. Use other inputs or `f64`.

- **Example:**

```rust
use ricemath_chem_props::{parse_record, record_eval};

let record = parse_record("example;;;cp;dippr100;200;400;2 0.5 0 0 0")?
    .expect("the line is not blank");
let cp = record_eval(&record, 300.0_f64)?;
println!("{cp}");
```

Printed result:

```text
152
```

- **Method:** The function calls the function of the form of the record (Antoine, Wagner, DIPPR, NASA 7 or Shomate).

### `is_inchikey`

- **In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.
- **Call:**

```rust
pub fn is_inchikey(key: &str) -> bool;
```

- **Inputs:**

  - `key`: type `&str`; unit see meaning; meaning: the text to check; limits: none stated.

- **Result:** type `bool`. True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists.

- **Errors:**

  - None. It never fails. It gives false for a text of the wrong form.

- **Example:**

```rust
use ricemath_chem_props::is_inchikey;

println!("{}", is_inchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"));
println!("{}", is_inchikey("invalid key"));
```

Printed result:

```text
true
false
```

- **Method:** The function checks the length and the character classes of the three parts of the key.

### `Compound::new`

- **In plain words:** Makes a checked key for a chemical from its name and, if you have them, its InChIKey and PubChem CID. Use it to label your records.
- **Call:**

```rust
pub fn new(
    name: &'a str,
    inchikey: Option<&'a str>,
    cid: Option<u64>,
) -> Result<Compound<'a>, Error>;
```

- **Inputs:**

  - `name`: type `&str`; unit see meaning; meaning: the name of the chemical; limits: not empty, not only white space.
  - `inchikey`: type `Option<&str>`; unit see meaning; meaning: an InChIKey or nothing; limits: must pass `is_inchikey`.
  - `cid`: type `Option<u64>`; unit see meaning; meaning: a PubChem CID or nothing; limits: above 0.

- **Result:** type `Result<Compound<'a>, Error>`. A key that holds the name and the identifiers.

The `Compound<'a>` struct holds the name, the optional InChIKey and the optional CID. It borrows the text. Read the fields with `name()`, `inchikey()` and `cid()`.

- **Errors:**

  - Cause: The name is empty, the InChIKey has the wrong form, or the CID is 0.
  - `Error::InvalidInput { name, reason }`: an input is outside its limits. `name` tells which input. Change that input to a value that the table allows.
  - This function gives no other error.

- **Example:**

```rust
use ricemath_chem_props::Compound;

let compound = Compound::new("example", None, Some(12345))?;
println!("{} {:?}", compound.name(), compound.cid());
```

Printed result:

```text
example Some(12345)
```

- **Method:** The function checks the name, then the InChIKey, then the CID, and keeps them without a copy.

### `dippr_100_batch`

- **In plain words:** Runs `dippr_100` for many temperatures. Each lane has the bits or the error of `dippr_100`.
- **Call:** `pub fn dippr_100_batch<T: Float>(c: &[T; 5], t: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>`
- **Inputs:** `c`: the coefficients of `dippr_100`. `t`: the temperatures in K. `out`: the results, as long as `t`.
- **Result:** `Result<(), BatchError>`. `out[i]` holds the result or the error of `dippr_100` for `t[i]`.
- **Errors:** `BatchError::LengthMismatch` when `out` and `t` differ in length. `out` is not written.
- **Example:** `dippr_100_batch(&[2.0, 0.5, 0.0, 0.0, 0.0], &[300.0], &mut out)?;`
- **Method:** The function calls `dippr_100` for each lane, in chunks of at most 64 lanes.

### `nasa7_cp_r_batch`

- **In plain words:** Runs `nasa7_cp_r` for many temperatures. Each lane has the bits or the error of `nasa7_cp_r`.
- **Call:** `pub fn nasa7_cp_r_batch<T: Float>(c: &[T; 7], t: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>`
- **Inputs:** `c`: the coefficients of `nasa7_cp_r`. `t`: the temperatures in K. `out`: the results, as long as `t`.
- **Result:** `Result<(), BatchError>`. `out[i]` holds the result or the error of `nasa7_cp_r` for `t[i]`.
- **Errors:** `BatchError::LengthMismatch` when `out` and `t` differ in length. `out` is not written.
- **Example:** `nasa7_cp_r_batch(&[3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], &[300.0], &mut out)?;`
- **Method:** The function calls `nasa7_cp_r` for each lane, in chunks of at most 64 lanes.

### `shomate_cp_batch`

- **In plain words:** Runs `shomate_cp` for many temperatures. Each lane has the bits or the error of `shomate_cp`.
- **Call:** `pub fn shomate_cp_batch<T: Float>(c: &[T; 8], t: &[T], out: &mut [Result<T, Error>]) -> Result<(), BatchError>`
- **Inputs:** `c`: the coefficients of `shomate_cp`. `t`: the temperatures in K. `out`: the results, as long as `t`.
- **Result:** `Result<(), BatchError>`. `out[i]` holds the result or the error of `shomate_cp` for `t[i]`.
- **Errors:** `BatchError::LengthMismatch` when `out` and `t` differ in length. `out` is not written.
- **Example:** `shomate_cp_batch(&[30.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], &[300.0], &mut out)?;`
- **Method:** The function calls `shomate_cp` for each lane, in chunks of at most 64 lanes.

### `batch_kernel`

- **In plain words:** Tells you which kernel the batch functions use.
- **Call:**

```rust
pub const fn batch_kernel() -> &'static str;
```

- **Inputs:** none.

- **Result:** type `&'static str`. Without the `simd` feature, the text is `scalar`. With `simd`, it is `avx2` when AVX2 is available, `neon` on ARM64, or `scalar` when no supported SIMD kernel is available.

- **Errors:** none. The function cannot fail.

- **Example:**

```rust
assert!(["scalar", "avx2", "neon"].contains(
    &ricemath_chem_props::batch_kernel()
));
```

- **Method:** It returns `scalar` without `simd`. With `simd`, it returns `avx2` when AVX2 is available, `neon` on ARM64, and `scalar` otherwise.

### `cg_tc_u`

- **In plain words:** The same calculation as [`cg_tc`](#cg_tc), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn cg_tc_u<T: Float>(sum: Measured<T>)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `cg_tc`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::constantinou_gani::cg_tc_u;
// Invented inputs, not property data.
let r = cg_tc_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `cg_tc_propagate`

- **In plain words:** The lower-level form of [`cg_tc_u`](#cg_tc_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn cg_tc_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `cg_tc_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::constantinou_gani::cg_tc_propagate;
// Invented inputs, not property data.
let p = cg_tc_propagate([2.0], [0.1], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `cg_pc_u`

- **In plain words:** The same calculation as [`cg_pc`](#cg_pc), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn cg_pc_u<T: Float>(sum: Measured<T>)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `cg_pc`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::constantinou_gani::cg_pc_u;
// Invented inputs, not property data.
let r = cg_pc_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `cg_pc_propagate`

- **In plain words:** The lower-level form of [`cg_pc_u`](#cg_pc_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn cg_pc_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `cg_pc_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::constantinou_gani::cg_pc_propagate;
// Invented inputs, not property data.
let p = cg_pc_propagate([2.0], [0.1], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `cg_vc_u`

- **In plain words:** The same calculation as [`cg_vc`](#cg_vc), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn cg_vc_u<T: Float>(sum: Measured<T>)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `cg_vc`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::constantinou_gani::cg_vc_u;
// Invented inputs, not property data.
let r = cg_vc_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `cg_vc_propagate`

- **In plain words:** The lower-level form of [`cg_vc_u`](#cg_vc_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn cg_vc_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `cg_vc_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::constantinou_gani::cg_vc_propagate;
// Invented inputs, not property data.
let p = cg_vc_propagate([2.0], [0.1], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `cg_tb_u`

- **In plain words:** The same calculation as [`cg_tb`](#cg_tb), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn cg_tb_u<T: Float>(sum: Measured<T>)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `cg_tb`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::constantinou_gani::cg_tb_u;
// Invented inputs, not property data.
let r = cg_tb_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `cg_tb_propagate`

- **In plain words:** The lower-level form of [`cg_tb_u`](#cg_tb_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn cg_tb_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `cg_tb_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::constantinou_gani::cg_tb_propagate;
// Invented inputs, not property data.
let p = cg_tb_propagate([2.0], [0.1], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `cg_tm_u`

- **In plain words:** The same calculation as [`cg_tm`](#cg_tm), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn cg_tm_u<T: Float>(sum: Measured<T>)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `cg_tm`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::constantinou_gani::cg_tm_u;
// Invented inputs, not property data.
let r = cg_tm_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `cg_tm_propagate`

- **In plain words:** The lower-level form of [`cg_tm_u`](#cg_tm_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn cg_tm_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `cg_tm_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::constantinou_gani::cg_tm_propagate;
// Invented inputs, not property data.
let p = cg_tm_propagate([2.0], [0.1], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `cg_omega_u`

- **In plain words:** The same calculation as [`cg_omega`](#cg_omega), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn cg_omega_u<T: Float>(sum: Measured<T>)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `cg_omega`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::constantinou_gani::cg_omega_u;
// Invented inputs, not property data.
let r = cg_omega_u(Measured::new(2.0, 0.1).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `cg_omega_propagate`

- **In plain words:** The lower-level form of [`cg_omega_u`](#cg_omega_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn cg_omega_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `cg_omega_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::constantinou_gani::cg_omega_propagate;
// Invented inputs, not property data.
let p = cg_omega_propagate([2.0], [0.1], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `rackett_volume_u`

- **In plain words:** The same calculation as [`rackett_volume`](#rackett_volume), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn rackett_volume_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    zra: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `pc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `pc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `zra`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `zra`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `rackett_volume`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::density::rackett_volume_u;
// Invented inputs, not property data.
let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
let r = rackett_volume_u(
    m(500.0, 1.0), m(4.0e6, 1.0e4),
    m(0.27, 0.002), m(300.0, 1.0),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `rackett_volume_propagate`

- **In plain words:** The lower-level form of [`rackett_volume_u`](#rackett_volume_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn rackett_volume_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 4]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 4]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 4]; 4]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `rackett_volume_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::density::rackett_volume_propagate;
// Invented inputs, not property data.
let p = rackett_volume_propagate(
    [500.0, 4.0e6, 0.27, 300.0],
    [1.0, 1.0e4, 0.002, 1.0],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `rackett_volume_ref_u`

- **In plain words:** The same calculation as [`rackett_volume_ref`](#rackett_volume_ref), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn rackett_volume_ref_u<T: Float>(
    tc: Measured<T>,
    zra: Measured<T>,
    t_ref: Measured<T>,
    v_ref: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `zra`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `zra`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t_ref`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t_ref`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `v_ref`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `v_ref`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `rackett_volume_ref`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::density::rackett_volume_ref_u;
// Invented inputs, not property data.
let r = rackett_volume_ref_u(
    Measured::new(500.0, 1.0).unwrap(),
    Measured::new(0.27, 0.002).unwrap(),
    Measured::new(290.0, 0.5).unwrap(),
    Measured::new(1.0e-4, 1.0e-6).unwrap(),
    Measured::new(350.0, 1.0).unwrap(),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `rackett_volume_ref_propagate`

- **In plain words:** The lower-level form of [`rackett_volume_ref_u`](#rackett_volume_ref_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn rackett_volume_ref_propagate<T: Float>(
    x: [T; 5],
    u: [T; 5],
    r: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 5]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 5]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 5]; 5]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `rackett_volume_ref_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::density::rackett_volume_ref_propagate;
// Invented inputs, not property data.
let p = rackett_volume_ref_propagate(
    [500.0, 0.27, 290.0, 1.0e-4, 350.0],
    [1.0, 0.002, 0.5, 1.0e-6, 1.0],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `costald_volume_u`

- **In plain words:** The same calculation as [`costald_volume`](#costald_volume), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn costald_volume_u<T: Float>(
    tc: Measured<T>,
    v_star: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `v_star`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `v_star`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `omega`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `omega`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `costald_volume`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::density::costald_volume_u;
// Invented inputs, not property data.
let r = costald_volume_u(
    Measured::new(500.0, 1.0).unwrap(),
    Measured::new(1.0e-4, 1.0e-6).unwrap(),
    Measured::new(0.3, 0.01).unwrap(),
    Measured::new(300.0, 1.0).unwrap(),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `costald_volume_propagate`

- **In plain words:** The lower-level form of [`costald_volume_u`](#costald_volume_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn costald_volume_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 4]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 4]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 4]; 4]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `costald_volume_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::density::costald_volume_propagate;
// Invented inputs, not property data.
let p = costald_volume_propagate(
    [500.0, 1.0e-4, 0.3, 300.0],
    [1.0, 1.0e-6, 0.01, 1.0],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `joback_tb_u`

- **In plain words:** The same calculation as [`joback_tb`](#joback_tb), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn joback_tb_u<T: Float>(sum: Measured<T>)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `joback_tb`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::joback::joback_tb_u;
// Invented inputs, not property data.
let r = joback_tb_u(Measured::new(300.0, 5.0).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `joback_tb_propagate`

- **In plain words:** The lower-level form of [`joback_tb_u`](#joback_tb_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn joback_tb_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `joback_tb_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::joback::joback_tb_propagate;
// Invented inputs, not property data.
let p = joback_tb_propagate([300.0], [5.0], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `joback_tm_u`

- **In plain words:** The same calculation as [`joback_tm`](#joback_tm), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn joback_tm_u<T: Float>(sum: Measured<T>)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `joback_tm`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::joback::joback_tm_u;
// Invented inputs, not property data.
let r = joback_tm_u(Measured::new(100.0, 5.0).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `joback_tm_propagate`

- **In plain words:** The lower-level form of [`joback_tm_u`](#joback_tm_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn joback_tm_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `joback_tm_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::joback::joback_tm_propagate;
// Invented inputs, not property data.
let p = joback_tm_propagate([100.0], [5.0], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `joback_tc_u`

- **In plain words:** The same calculation as [`joback_tc`](#joback_tc), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn joback_tc_u<T: Float>(
    tb: Measured<T>,
    sum: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tb`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tb`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `joback_tc`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::joback::joback_tc_u;
// Invented inputs, not property data.
let r = joback_tc_u(
    Measured::new(400.0, 2.0).unwrap(),
    Measured::new(0.3, 0.01).unwrap(),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `joback_tc_propagate`

- **In plain words:** The lower-level form of [`joback_tc_u`](#joback_tc_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn joback_tc_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 2]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 2]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 2]; 2]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `joback_tc_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::joback::joback_tc_propagate;
// Invented inputs, not property data.
let p = joback_tc_propagate([400.0, 0.3], [2.0, 0.01], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `joback_pc_u`

- **In plain words:** The same calculation as [`joback_pc`](#joback_pc), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn joback_pc_u<T: Float>(
    atoms: Measured<T>,
    sum: Measured<T>,
) -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `atoms`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `atoms`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `joback_pc`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::joback::joback_pc_u;
// Invented inputs, not property data.
let r = joback_pc_u(
    Measured::new(10.0, 0.0).unwrap(),
    Measured::new(0.1, 0.001).unwrap(),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `joback_pc_propagate`

- **In plain words:** The lower-level form of [`joback_pc_u`](#joback_pc_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn joback_pc_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 2]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 2]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 2]; 2]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `joback_pc_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::joback::joback_pc_propagate;
// Invented inputs, not property data.
let p = joback_pc_propagate([10.0, 0.1], [0.0, 0.001], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

## Errors

`Error` is non-exhaustive. Include a fallback arm when you match it.

- `Error::InvalidInput { name, reason }` names the first invalid argument in signature order. Causes: NaN, infinity, a failed domain rule, slices of different length, or a bad record field.
- `Error::NoValue { reason }` means that the calculation cannot give a finite value in the output type, or that the method needs a non-negative result and gets a negative one.
- A calculation that underflows to zero in `f64` gives zero. An Antoine inverse that no temperature can give also returns `NoValue`.
- `is_inchikey` gives `false` for a bad key. It gives no error.

Use positive absolute temperatures. The exception is Antoine: its temperature follows its coefficients and needs `t + c > 0`. Methods that use differences from the critical temperature need `t <= tc`. COSTALD needs `0.25 <= t / tc <= 0.95`. The Watson reference temperature and the boiling temperatures used below the critical point must be below `tc`. The Rackett reference temperature may equal `tc`. DIPPR forms also check limits of their own coefficients. You choose valid coefficient ranges, including the NASA temperature range. These checks do not prove that a method fits your chemical.

## Number types

The sealed `Float` trait gives `f32` and `f64`. Each function computes in `f64` and rounds once to the type that you ask for. A result that `f64` can hold may give `NoValue` in `f32`. `parse_record` stores `f64` coefficients. `record_eval` accepts either type. All transcendental functions use `libm`. The core allocates nothing and forbids unsafe code.

## Accuracy

Each function was compared with a separate calculation at 60 digits. The comparison used invented inputs. It covers 59 functions in `f32` and `f64`: 2,228 test rows, 1,102 of them rows that must give an error. [The validation report](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/validation-report.json) holds the numbers.

The error is measured in units of `epsilon * scale`. `epsilon` is the smallest step of the type. `scale` is the size of the result. The largest error is 105.8 units for `f64` and 0.4694 units for `f32`. Each test row has its own bound, and no row is above its bound.

These tests check that the code evaluates each equation correctly. They are not measurements of real chemicals. No other property library was used for a comparison. The constants of the methods are not yet checked against the original papers.

## Sources

The crate writes each method from its equation. It embeds no property data and copies no code of another library. The equations were recalled, and the papers were not read while the crate was written.

- Vapor pressure: Antoine (1888); Wagner (1973).
- Corresponding states: Lee and Kesler (1975); Ambrose and Walton (1989); Pitzer et al. (1955).
- DIPPR forms: the equation forms of the AIChE DIPPR project 801. No coefficient data is included.
- Ideal-gas polynomials: McBride, Zehe and Gordon (2002), NASA/TP-2002-211556; Shomate (1954).
- Liquid volume: Rackett (1970); Spencer and Danner (1972); Hankinson and Thomson (1979), COSTALD.
- Transport: Letsou and Stiel (1973); Neufeld, Janzen and Aziz (1972); the Sato-Riedel and Eucken relations from textbook literature of Reid, Prausnitz and Poling.
- Vaporization: Watson (1943); Pitzer et al. (1955); Riedel (1954); Chen (1965).
- Group contributions: Joback and Reid (1987); Lydersen (1955); Constantinou and Gani (1994); Constantinou, Gani and O'Connell (1995).
- Record loader: the own record format of the crate. It has no external source.

See [PROVENANCE.md](https://github.com/ricemath/ricemath-chem-props/blob/main/PROVENANCE.md) for the table of sources, with the column that says what was read.
The specs in [spec/](https://github.com/ricemath/ricemath-chem-props/blob/main/spec/) hold the method of each group of functions.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](https://github.com/ricemath/ricemath-chem-props/blob/main/Cargo.toml). See [NOTICE](https://github.com/ricemath/ricemath-chem-props/blob/main/NOTICE).


### Inverse and mixture bindings

All 14 inverse-temperature and mixture functions are available through C, Java,
WebAssembly, Python, Perl, MATLAB/Octave and Excel XLL. Native calls are also
shown on the [R page](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/r.md),
[Fortran page](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/fortran.md)
and [COBOL page](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/cobol.md).


## Release notes

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `dippr_100_batch`, `nasa7_cp_r_batch` and `shomate_cp_batch`: one call for many temperatures. Each result has the same bits as the function for one temperature. `batch_kernel` gives the name of the code that they use.
- No change to the other functions or their results.

### Rust 0.1.1 (2026-12-08)

- Patch release of the crate on crates.io.
- The functions do not change from release 0.1.0.

### Rust 0.1.0 (2026-12-07)

- First release of the crate on crates.io.
- Pure-component correlations for `f32` and `f64`. The crate has no allocation, needs only `libm`, and works with `no_std`.
- The crate holds no property data. You give all coefficients and group contributions.
- Shared items: `Float`, `Error`, `Compound`, `Form`, `Record`, `GAS_CONSTANT`, `INCHIKEY_LEN`, `VERSION` and the format check `is_inchikey`.
- 59 functions for vapor pressure, DIPPR forms, ideal-gas heat capacity, liquid volume, transport properties, enthalpy of vaporization, group contributions and the coefficient loader. Each has a section above.
- The functions agree with an independent check on test inputs.

The full list of releases of all languages is in [CHANGELOG.md](https://github.com/ricemath/ricemath-chem-props/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-chem-props/issues).

### `joback_vc_u`

- **In plain words:** The same calculation as [`joback_vc`](#joback_vc), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn joback_vc_u<T: Float>(
    sum: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `joback_vc`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::joback::joback_vc_u;
// Invented inputs, not property data.
let r = joback_vc_u(Measured::new(3.0, 0.5).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `joback_vc_propagate`

- **In plain words:** The lower-level form of [`joback_vc_u`](#joback_vc_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn joback_vc_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `joback_vc_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::joback::joback_vc_propagate;
// Invented inputs, not property data.
let p = joback_vc_propagate([3.0], [0.5], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `joback_hf_u`

- **In plain words:** The same calculation as [`joback_hf`](#joback_hf), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn joback_hf_u<T: Float>(
    sum: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `joback_hf`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::joback::joback_hf_u;
// Invented inputs, not property data.
let r = joback_hf_u(Measured::new(3.0, 0.5).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `joback_hf_propagate`

- **In plain words:** The lower-level form of [`joback_hf_u`](#joback_hf_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn joback_hf_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `joback_hf_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::joback::joback_hf_propagate;
// Invented inputs, not property data.
let p = joback_hf_propagate([3.0], [0.5], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `joback_gf_u`

- **In plain words:** The same calculation as [`joback_gf`](#joback_gf), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn joback_gf_u<T: Float>(
    sum: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `joback_gf`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::joback::joback_gf_u;
// Invented inputs, not property data.
let r = joback_gf_u(Measured::new(3.0, 0.5).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `joback_gf_propagate`

- **In plain words:** The lower-level form of [`joback_gf_u`](#joback_gf_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn joback_gf_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `joback_gf_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::joback::joback_gf_propagate;
// Invented inputs, not property data.
let p = joback_gf_propagate([3.0], [0.5], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `joback_hvap_u`

- **In plain words:** The same calculation as [`joback_hvap`](#joback_hvap), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn joback_hvap_u<T: Float>(
    sum: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `joback_hvap`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::joback::joback_hvap_u;
// Invented inputs, not property data.
let r = joback_hvap_u(Measured::new(3.0, 0.5).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `joback_hvap_propagate`

- **In plain words:** The lower-level form of [`joback_hvap_u`](#joback_hvap_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn joback_hvap_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `joback_hvap_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::joback::joback_hvap_propagate;
// Invented inputs, not property data.
let p = joback_hvap_propagate([3.0], [0.5], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `joback_hfus_u`

- **In plain words:** The same calculation as [`joback_hfus`](#joback_hfus), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn joback_hfus_u<T: Float>(
    sum: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `joback_hfus`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::joback::joback_hfus_u;
// Invented inputs, not property data.
let r = joback_hfus_u(Measured::new(3.0, 0.5).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `joback_hfus_propagate`

- **In plain words:** The lower-level form of [`joback_hfus_u`](#joback_hfus_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn joback_hfus_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `joback_hfus_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::joback::joback_hfus_propagate;
// Invented inputs, not property data.
let p = joback_hfus_propagate([3.0], [0.5], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `lydersen_tc_u`

- **In plain words:** The same calculation as [`lydersen_tc`](#lydersen_tc), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn lydersen_tc_u<T: Float>(
    tb: Measured<T>,
    sum: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tb`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tb`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `lydersen_tc`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::lydersen::lydersen_tc_u;
// Invented inputs, not property data.
let r = lydersen_tc_u(
    Measured::new(300.0, 2.0).unwrap(),
    Measured::new(0.25, 0.01).unwrap(),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `lydersen_tc_propagate`

- **In plain words:** The lower-level form of [`lydersen_tc_u`](#lydersen_tc_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn lydersen_tc_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 2]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 2]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 2]; 2]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `lydersen_tc_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::lydersen::lydersen_tc_propagate;
// Invented inputs, not property data.
let p = lydersen_tc_propagate(
    [300.0, 0.25],
    [2.0, 0.01],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `lydersen_pc_u`

- **In plain words:** The same calculation as [`lydersen_pc`](#lydersen_pc), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn lydersen_pc_u<T: Float>(
    mw: Measured<T>,
    sum: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `mw`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `mw`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `lydersen_pc`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::lydersen::lydersen_pc_u;
// Invented inputs, not property data.
let r = lydersen_pc_u(
    Measured::new(100.0, 1.0).unwrap(),
    Measured::new(0.2, 0.01).unwrap(),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `lydersen_pc_propagate`

- **In plain words:** The lower-level form of [`lydersen_pc_u`](#lydersen_pc_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn lydersen_pc_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 2]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 2]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 2]; 2]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `lydersen_pc_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::lydersen::lydersen_pc_propagate;
// Invented inputs, not property data.
let p = lydersen_pc_propagate([100.0, 0.2], [1.0, 0.01], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `lydersen_vc_u`

- **In plain words:** The same calculation as [`lydersen_vc`](#lydersen_vc), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn lydersen_vc_u<T: Float>(
    sum: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sum`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sum`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `lydersen_vc`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::lydersen::lydersen_vc_u;
// Invented inputs, not property data.
let r = lydersen_vc_u(Measured::new(0.2, 0.01).unwrap()).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `lydersen_vc_propagate`

- **In plain words:** The lower-level form of [`lydersen_vc_u`](#lydersen_vc_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn lydersen_vc_propagate<T: Float>(
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `lydersen_vc_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::lydersen::lydersen_vc_propagate;
// Invented inputs, not property data.
let p = lydersen_vc_propagate([0.2], [0.01], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `lorentz_sigma_u`

- **In plain words:** The same calculation as [`lorentz_sigma`](#lorentz_sigma), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn lorentz_sigma_u<T: Float>(
    sigma_i: Measured<T>,
    sigma_j: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `sigma_i`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sigma_i`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `sigma_j`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sigma_j`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `lorentz_sigma`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::mixture::lorentz_sigma_u;
// Invented inputs, not property data.
let r = lorentz_sigma_u(
    Measured::new(3.0, 0.1).unwrap(),
    Measured::new(3.5, 0.1).unwrap(),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `lorentz_sigma_propagate`

- **In plain words:** The lower-level form of [`lorentz_sigma_u`](#lorentz_sigma_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn lorentz_sigma_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 2]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 2]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 2]; 2]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `lorentz_sigma_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::mixture::lorentz_sigma_propagate;
// Invented inputs, not property data.
let p = lorentz_sigma_propagate([3.0, 3.5], [0.1, 0.1], None).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `berthelot_epsilon_u`

- **In plain words:** The same calculation as [`berthelot_epsilon`](#berthelot_epsilon), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn berthelot_epsilon_u<T: Float>(
    eps_i: Measured<T>,
    eps_j: Measured<T>,
    k_ij: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `eps_i`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `eps_i`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `eps_j`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `eps_j`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `k_ij`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `k_ij`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `berthelot_epsilon`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::mixture::berthelot_epsilon_u;
// Invented inputs, not property data.
let r = berthelot_epsilon_u(
    Measured::new(100.0, 2.0).unwrap(),
    Measured::new(120.0, 2.0).unwrap(),
    Measured::new(0.1, 0.01).unwrap(),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `berthelot_epsilon_propagate`

- **In plain words:** The lower-level form of [`berthelot_epsilon_u`](#berthelot_epsilon_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn berthelot_epsilon_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 3]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 3]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 3]; 3]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `berthelot_epsilon_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::mixture::berthelot_epsilon_propagate;
// Invented inputs, not property data.
let p = berthelot_epsilon_propagate(
    [100.0, 120.0, 0.1],
    [2.0, 2.0, 0.01],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `letsou_stiel_viscosity_u`

- **In plain words:** The same calculation as [`letsou_stiel_viscosity`](#letsou_stiel_viscosity), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn letsou_stiel_viscosity_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    mw: Measured<T>,
    t: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `pc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `pc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `omega`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `omega`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `mw`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `mw`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `letsou_stiel_viscosity`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::transport::letsou_stiel_viscosity_u;
// Invented inputs, not property data.
let r = letsou_stiel_viscosity_u(
    Measured::new(600.0, 5.0).unwrap(),
    Measured::new(3.0e6, 1.0e4).unwrap(),
    Measured::new(0.3, 0.01).unwrap(),
    Measured::new(100.0, 1.0).unwrap(),
    Measured::new(350.0, 1.0).unwrap(),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `letsou_stiel_viscosity_propagate`

- **In plain words:** The lower-level form of [`letsou_stiel_viscosity_u`](#letsou_stiel_viscosity_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn letsou_stiel_viscosity_propagate<T: Float>(
    x: [T; 5],
    u: [T; 5],
    r: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 5]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 5]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 5]; 5]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `letsou_stiel_viscosity_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::transport::letsou_stiel_viscosity_propagate;
// Invented inputs, not property data.
let p = letsou_stiel_viscosity_propagate(
    [600.0, 3.0e6, 0.3, 100.0, 350.0],
    [5.0, 1.0e4, 0.01, 1.0, 1.0],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `chapman_enskog_viscosity_u`

- **In plain words:** The same calculation as [`chapman_enskog_viscosity`](#chapman_enskog_viscosity), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn chapman_enskog_viscosity_u<T: Float>(
    mw: Measured<T>,
    sigma: Measured<T>,
    eps_k: Measured<T>,
    t: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `mw`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `mw`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `sigma`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `sigma`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `eps_k`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `eps_k`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `chapman_enskog_viscosity`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::transport::chapman_enskog_viscosity_u;
// Invented inputs, not property data.
let r = chapman_enskog_viscosity_u(
    Measured::new(30.0, 0.5).unwrap(),
    Measured::new(4.0, 0.05).unwrap(),
    Measured::new(200.0, 5.0).unwrap(),
    Measured::new(400.0, 2.0).unwrap(),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `chapman_enskog_viscosity_propagate`

- **In plain words:** The lower-level form of [`chapman_enskog_viscosity_u`](#chapman_enskog_viscosity_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn chapman_enskog_viscosity_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 4]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 4]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 4]; 4]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `chapman_enskog_viscosity_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::transport::chapman_enskog_viscosity_propagate;
// Invented inputs, not property data.
let p = chapman_enskog_viscosity_propagate(
    [30.0, 4.0, 200.0, 400.0],
    [0.5, 0.05, 5.0, 2.0],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `sato_riedel_conductivity_u`

- **In plain words:** The same calculation as [`sato_riedel_conductivity`](#sato_riedel_conductivity), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn sato_riedel_conductivity_u<T: Float>(
    tc: Measured<T>,
    tb: Measured<T>,
    mw: Measured<T>,
    t: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `tb`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tb`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `mw`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `mw`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `sato_riedel_conductivity`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::transport::sato_riedel_conductivity_u;
// Invented inputs, not property data.
let r = sato_riedel_conductivity_u(
    Measured::new(600.0, 5.0).unwrap(),
    Measured::new(400.0, 2.0).unwrap(),
    Measured::new(100.0, 1.0).unwrap(),
    Measured::new(300.0, 1.0).unwrap(),
).unwrap();
assert!(r.std_dev >= 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `sato_riedel_conductivity_propagate`

- **In plain words:** The lower-level form of [`sato_riedel_conductivity_u`](#sato_riedel_conductivity_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn sato_riedel_conductivity_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 4]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 4]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 4]; 4]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, N>, UncertainError>`. It holds the result of `sato_riedel_conductivity_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::transport::sato_riedel_conductivity_propagate;
// Invented inputs, not property data.
let p = sato_riedel_conductivity_propagate(
    [600.0, 400.0, 100.0, 300.0],
    [5.0, 2.0, 1.0, 1.0],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `record_eval_u`

- **In plain words:** The same calculation as [`record_eval`](#record_eval), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn record_eval_u<T: Float>(
    record: &Record<'_>,
    t: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `record`: type `&Record<'_>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `record`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `record_eval`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::loader::{parse_record, record_eval_u};
use ricemath_chem_props::uncertain::Measured;
// Invented test coefficients, not property data.
let rec = parse_record(
    "example;;;cp;dippr100;200;400;2 0.5 0 0 0").unwrap(,
).unwrap();
let r = record_eval_u(
    &rec,
    Measured::new(300.0, 1.0).unwrap(),
).unwrap();
assert!((r.std_dev - 0.5).abs() < 1e-12);
```

- **Method:** First-order propagation with exact derivatives.

### `record_eval_propagate`

- **In plain words:** The lower-level form of [`record_eval_u`](#record_eval_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn record_eval_propagate<T: Float>(
    record: &Record<'_>,
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
)
    -> Result<Propagated<T, 1>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 1]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 1]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 1]; 1]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 1>, UncertainError>`. It holds the result of `record_eval_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::loader::{parse_record, record_eval_propagate};
// Invented test coefficients, not property data.
let rec = parse_record(
    "example;;;cp;dippr100;200;400;2 0.5 0 0 0").unwrap(,
).unwrap();
let p = record_eval_propagate(&rec, [300.0_f64], [1.0], None).unwrap();
assert!((p.gradient[0] - 0.5).abs() < 1e-12);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `eucken_conductivity_u`

- **In plain words:** The same calculation as [`eucken_conductivity`](#eucken_conductivity), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn eucken_conductivity_u<T: Float>(
    mw: Measured<T>,
    cv: Measured<T>,
    eta: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `mw`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `mw`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `cv`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `cv`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `eta`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `eta`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `eucken_conductivity`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::transport::eucken_conductivity_u;
// Invented inputs, not property data.
let r = eucken_conductivity_u(
    Measured::new(44.0, 0.1).unwrap(),
    Measured::new(30.0, 0.5).unwrap(),
    Measured::new(1.0e-5, 1.0e-7).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `eucken_conductivity_propagate`

- **In plain words:** The lower-level form of [`eucken_conductivity_u`](#eucken_conductivity_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn eucken_conductivity_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
)
    -> Result<Propagated<T, 3>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 3]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 3]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 3]; 3]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 3>, UncertainError>`. It holds the result of `eucken_conductivity_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::transport::eucken_conductivity_propagate;
// Invented inputs, not property data.
let p = eucken_conductivity_propagate(
    [44.0, 30.0, 1.0e-5],
    [0.1, 0.5, 1.0e-7],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `eucken_modified_conductivity_u`

- **In plain words:** The same calculation as [`eucken_modified_conductivity`](#eucken_modified_conductivity), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn eucken_modified_conductivity_u<T: Float>(
    mw: Measured<T>,
    cv: Measured<T>,
    eta: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `mw`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `mw`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `cv`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `cv`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `eta`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `eta`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `eucken_modified_conductivity`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::transport::eucken_modified_conductivity_u;
// Invented inputs, not property data.
let r = eucken_modified_conductivity_u(
    Measured::new(44.0, 0.1).unwrap(),
    Measured::new(30.0, 0.5).unwrap(),
    Measured::new(1.0e-5, 1.0e-7).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `eucken_modified_conductivity_propagate`

- **In plain words:** The lower-level form of [`eucken_modified_conductivity_u`](#eucken_modified_conductivity_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn eucken_modified_conductivity_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
)
    -> Result<Propagated<T, 3>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 3]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 3]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 3]; 3]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 3>, UncertainError>`. It holds the result of `eucken_modified_conductivity_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::transport::{
    eucken_modified_conductivity_propagate,
};
// Invented inputs, not property data.
let p = eucken_modified_conductivity_propagate(
    [44.0, 30.0, 1.0e-5],
    [0.1, 0.5, 1.0e-7],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `antoine_pressure_u`

- **In plain words:** The same calculation as [`antoine_pressure`](#antoine_pressure), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn antoine_pressure_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
    c: Measured<T>,
    t: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `a`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `a`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `b`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `b`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `c`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `c`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `antoine_pressure`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vapor::antoine_pressure_u;
// Invented inputs, not property data.
let r = antoine_pressure_u(
    Measured::new(5.0, 0.01).unwrap(),
    Measured::new(1200.0, 5.0).unwrap(),
    Measured::new(-40.0, 0.5).unwrap(),
    Measured::new(350.0, 0.5).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `antoine_pressure_propagate`

- **In plain words:** The lower-level form of [`antoine_pressure_u`](#antoine_pressure_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn antoine_pressure_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
)
    -> Result<Propagated<T, 4>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 4]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 4]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 4]; 4]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 4>, UncertainError>`. It holds the result of `antoine_pressure_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::vapor::antoine_pressure_propagate;
// Invented inputs, not property data.
let p = antoine_pressure_propagate(
    [5.0, 1200.0, -40.0, 350.0],
    [0.01, 5.0, 0.5, 0.5],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `antoine_temperature_u`

- **In plain words:** The same calculation as [`antoine_temperature`](#antoine_temperature), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn antoine_temperature_u<T: Float>(
    a: Measured<T>,
    b: Measured<T>,
    c: Measured<T>,
    p: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `a`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `a`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `b`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `b`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `c`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `c`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `p`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `p`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `antoine_temperature`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vapor::antoine_temperature_u;
// Invented inputs, not property data.
let r = antoine_temperature_u(
    Measured::new(5.0, 0.01).unwrap(),
    Measured::new(1200.0, 5.0).unwrap(),
    Measured::new(-40.0, 0.5).unwrap(),
    Measured::new(1.0e3, 10.0).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `antoine_temperature_propagate`

- **In plain words:** The lower-level form of [`antoine_temperature_u`](#antoine_temperature_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn antoine_temperature_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
)
    -> Result<Propagated<T, 4>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 4]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 4]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 4]; 4]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 4>, UncertainError>`. It holds the result of `antoine_temperature_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::vapor::antoine_temperature_propagate;
// Invented inputs, not property data.
let p = antoine_temperature_propagate(
    [5.0, 1200.0, -40.0, 1.0e3],
    [0.01, 5.0, 0.5, 10.0],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `lee_kesler_pressure_u`

- **In plain words:** The same calculation as [`lee_kesler_pressure`](#lee_kesler_pressure), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn lee_kesler_pressure_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `pc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `pc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `omega`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `omega`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `lee_kesler_pressure`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vapor_cs::lee_kesler_pressure_u;
// Invented inputs, not property data.
let r = lee_kesler_pressure_u(
    Measured::new(560.0, 2.0).unwrap(),
    Measured::new(4.5e6, 1.0e4).unwrap(),
    Measured::new(0.35, 0.01).unwrap(),
    Measured::new(300.0, 1.0).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `lee_kesler_pressure_propagate`

- **In plain words:** The lower-level form of [`lee_kesler_pressure_u`](#lee_kesler_pressure_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn lee_kesler_pressure_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
)
    -> Result<Propagated<T, 4>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 4]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 4]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 4]; 4]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 4>, UncertainError>`. It holds the result of `lee_kesler_pressure_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::vapor_cs::lee_kesler_pressure_propagate;
// Invented inputs, not property data.
let p = lee_kesler_pressure_propagate(
    [560.0, 4.5e6, 0.35, 300.0],
    [2.0, 1.0e4, 0.01, 1.0],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `ambrose_walton_pressure_u`

- **In plain words:** The same calculation as [`ambrose_walton_pressure`](#ambrose_walton_pressure), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn ambrose_walton_pressure_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `pc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `pc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `omega`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `omega`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `ambrose_walton_pressure`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vapor_cs::ambrose_walton_pressure_u;
// Invented inputs, not property data.
let r = ambrose_walton_pressure_u(
    Measured::new(560.0, 2.0).unwrap(),
    Measured::new(4.5e6, 1.0e4).unwrap(),
    Measured::new(0.35, 0.01).unwrap(),
    Measured::new(300.0, 1.0).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `ambrose_walton_pressure_propagate`

- **In plain words:** The lower-level form of [`ambrose_walton_pressure_u`](#ambrose_walton_pressure_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn ambrose_walton_pressure_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
)
    -> Result<Propagated<T, 4>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 4]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 4]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 4]; 4]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 4>, UncertainError>`. It holds the result of `ambrose_walton_pressure_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::vapor_cs::ambrose_walton_pressure_propagate;
// Invented inputs, not property data.
let p = ambrose_walton_pressure_propagate(
    [560.0, 4.5e6, 0.35, 300.0],
    [2.0, 1.0e4, 0.01, 1.0],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `acentric_factor_u`

- **In plain words:** The same calculation as [`acentric_factor`](#acentric_factor), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn acentric_factor_u<T: Float>(
    pc: Measured<T>,
    psat: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `pc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `pc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `psat`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `psat`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `acentric_factor`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vapor_cs::acentric_factor_u;
// Invented inputs, not property data.
let r = acentric_factor_u(
    Measured::new(4.5e6, 1.0e4).unwrap(),
    Measured::new(5.0e5, 1.0e3).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `acentric_factor_propagate`

- **In plain words:** The lower-level form of [`acentric_factor_u`](#acentric_factor_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn acentric_factor_propagate<T: Float>(
    x: [T; 2],
    u: [T; 2],
    r: Option<&[[T; 2]; 2]>,
)
    -> Result<Propagated<T, 2>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 2]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 2]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 2]; 2]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 2>, UncertainError>`. It holds the result of `acentric_factor_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::vapor_cs::acentric_factor_propagate;
// Invented inputs, not property data.
let p = acentric_factor_propagate(
    [4.5e6, 5.0e5],
    [1.0e4, 1.0e3],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `lee_kesler_acentric_u`

- **In plain words:** The same calculation as [`lee_kesler_acentric`](#lee_kesler_acentric), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn lee_kesler_acentric_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    tb: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `pc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `pc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `tb`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tb`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `lee_kesler_acentric`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vapor_cs::lee_kesler_acentric_u;
// Invented inputs, not property data.
let r = lee_kesler_acentric_u(
    Measured::new(640.0, 2.0).unwrap(),
    Measured::new(3.2e6, 1.0e4).unwrap(),
    Measured::new(400.0, 1.0).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `lee_kesler_acentric_propagate`

- **In plain words:** The lower-level form of [`lee_kesler_acentric_u`](#lee_kesler_acentric_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn lee_kesler_acentric_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
)
    -> Result<Propagated<T, 3>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 3]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 3]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 3]; 3]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 3>, UncertainError>`. It holds the result of `lee_kesler_acentric_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::vapor_cs::lee_kesler_acentric_propagate;
// Invented inputs, not property data.
let p = lee_kesler_acentric_propagate(
    [640.0, 3.2e6, 400.0],
    [2.0, 1.0e4, 1.0],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `watson_enthalpy_u`

- **In plain words:** The same calculation as [`watson_enthalpy`](#watson_enthalpy), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn watson_enthalpy_u<T: Float>(
    tc: Measured<T>,
    t_ref: Measured<T>,
    h_ref: Measured<T>,
    n: Measured<T>,
    t: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t_ref`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t_ref`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `h_ref`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `h_ref`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `n`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `n`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `watson_enthalpy`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vaporization::watson_enthalpy_u;
// Invented inputs, not property data.
let r = watson_enthalpy_u(
    Measured::new(560.0, 1.0).unwrap(),
    Measured::new(350.0, 0.5).unwrap(),
    Measured::new(30000.0, 100.0).unwrap(),
    Measured::new(0.38, 0.01).unwrap(),
    Measured::new(300.0, 0.5).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `watson_enthalpy_propagate`

- **In plain words:** The lower-level form of [`watson_enthalpy_u`](#watson_enthalpy_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn watson_enthalpy_propagate<T: Float>(
    x: [T; 5],
    u: [T; 5],
    r: Option<&[[T; 5]; 5]>,
)
    -> Result<Propagated<T, 5>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 5]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 5]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 5]; 5]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 5>, UncertainError>`. It holds the result of `watson_enthalpy_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::vaporization::watson_enthalpy_propagate;
// Invented inputs, not property data.
let p = watson_enthalpy_propagate(
    [560.0, 350.0, 30000.0, 0.38, 300.0],
    [1.0, 0.5, 100.0, 0.01, 0.5],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `pitzer_enthalpy_u`

- **In plain words:** The same calculation as [`pitzer_enthalpy`](#pitzer_enthalpy), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn pitzer_enthalpy_u<T: Float>(
    tc: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `omega`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `omega`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `t`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `t`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `pitzer_enthalpy`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vaporization::pitzer_enthalpy_u;
// Invented inputs, not property data.
let r = pitzer_enthalpy_u(
    Measured::new(560.0, 1.0).unwrap(),
    Measured::new(0.35, 0.01).unwrap(),
    Measured::new(300.0, 0.5).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `pitzer_enthalpy_propagate`

- **In plain words:** The lower-level form of [`pitzer_enthalpy_u`](#pitzer_enthalpy_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn pitzer_enthalpy_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
)
    -> Result<Propagated<T, 3>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 3]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 3]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 3]; 3]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 3>, UncertainError>`. It holds the result of `pitzer_enthalpy_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::vaporization::pitzer_enthalpy_propagate;
// Invented inputs, not property data.
let p = pitzer_enthalpy_propagate(
    [560.0, 0.35, 300.0],
    [1.0, 0.01, 0.5],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `riedel_enthalpy_u`

- **In plain words:** The same calculation as [`riedel_enthalpy`](#riedel_enthalpy), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn riedel_enthalpy_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    tb: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `pc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `pc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `tb`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tb`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `riedel_enthalpy`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vaporization::riedel_enthalpy_u;
// Invented inputs, not property data.
let r = riedel_enthalpy_u(
    Measured::new(560.0, 1.0).unwrap(),
    Measured::new(4.5e6, 1.0e4).unwrap(),
    Measured::new(350.0, 0.5).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `riedel_enthalpy_propagate`

- **In plain words:** The lower-level form of [`riedel_enthalpy_u`](#riedel_enthalpy_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn riedel_enthalpy_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
)
    -> Result<Propagated<T, 3>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 3]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 3]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 3]; 3]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 3>, UncertainError>`. It holds the result of `riedel_enthalpy_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::vaporization::riedel_enthalpy_propagate;
// Invented inputs, not property data.
let p = riedel_enthalpy_propagate(
    [560.0, 4.5e6, 350.0],
    [1.0, 1.0e4, 0.5],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

### `chen_enthalpy_u`

- **In plain words:** The same calculation as [`chen_enthalpy`](#chen_enthalpy), for numbers that come with an uncertainty.
- **Call:**

```rust
pub fn chen_enthalpy_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    tb: Measured<T>,
)
    -> Result<Uncertain<T>, UncertainError>;
```

- **Inputs:**

  - `tc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `pc`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `pc`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN
  - `tb`: type `Measured<T>`; unit as in the plain function; meaning: the measured number (value and std_dev) of the input `tb`; limits: the limits of the plain function, and std_dev not negative, infinite or NaN

- **Result:** `Result<Uncertain<T>, UncertainError>`. The value has the same bits as `chen_enthalpy`; it comes with its std_dev and a near_limit warning when needed.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::uncertain::Measured;
use ricemath_chem_props::vaporization::chen_enthalpy_u;
// Invented inputs, not property data.
let r = chen_enthalpy_u(
    Measured::new(560.0, 1.0).unwrap(),
    Measured::new(4.5e6, 1.0e4).unwrap(),
    Measured::new(350.0, 0.5).unwrap(),
).unwrap();
assert!(r.std_dev > 0.0);
```

- **Method:** First-order propagation with exact derivatives.

### `chen_enthalpy_propagate`

- **In plain words:** The lower-level form of [`chen_enthalpy_u`](#chen_enthalpy_u). It takes arrays and gives the gradient too.
- **Call:**

```rust
pub fn chen_enthalpy_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    r: Option<&[[T; 3]; 3]>,
)
    -> Result<Propagated<T, 3>, UncertainError>;
```

- **Inputs:**

  - `x`: type `[T; 3]`; unit as in the plain function; meaning: the values; limits: the limits of the plain function
  - `u`: type `[T; 3]`; unit as in the plain function; meaning: the standard deviations; limits: not negative, infinite or NaN
  - `r`: type `Option<&[[T; 3]; 3]>`; unit as in the plain function; meaning: the correlation matrix, or None for the identity; limits: symmetric, diagonal 1, positive semidefinite

- **Result:** `Result<Propagated<T, 3>, UncertainError>`. It holds the result of `chen_enthalpy_u` and the full gradient.
- **Errors:** `UncertainError`: a bad std_dev, a bad matrix, or the error of the plain call.
- **Example:**

```rust
use ricemath_chem_props::vaporization::chen_enthalpy_propagate;
// Invented inputs, not property data.
let p = chen_enthalpy_propagate(
    [560.0, 4.5e6, 350.0],
    [1.0, 1.0e4, 0.5],
    None,
).unwrap();
assert!(p.output.std_dev >= 0.0);
```

- **Method:** The variance is the sum of g[i] g[j] u[i] u[j] r[i][j].

Not in this language: record_eval_propagate, record_eval_u, eucken_conductivity_propagate, eucken_conductivity_u, eucken_modified_conductivity_propagate, eucken_modified_conductivity_u, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature_propagate, antoine_temperature_u, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure_propagate, lee_kesler_pressure_u, chen_enthalpy_propagate, chen_enthalpy_u, pitzer_enthalpy_propagate, pitzer_enthalpy_u, riedel_enthalpy_propagate, riedel_enthalpy_u, watson_enthalpy_propagate, watson_enthalpy_u, batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch (the batch functions of the Rust crate)..

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
