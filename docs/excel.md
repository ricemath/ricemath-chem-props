# ricemath-chem-props, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-chem-props/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-chem-props/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-chem-props/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#vb)

ricemath-chem-props works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it.
A process engineer needs these numbers to size a pump, a boiler or a distillation column.
A student needs them to check a hand calculation.
The library does not hold a table of chemicals. You bring your own numbers for the chemical, and the library does the maths.
For example, you know the three Antoine numbers of a liquid and its temperature. You call `antoine_pressure`, and it tells you the pressure of the vapor above the liquid at that temperature.
In Excel, you type a formula such as `=CHEMPROPS.ANTOINE_PRESSURE(8, 1500, -40, 300)` in a cell.
The library has the same functions in many languages, and the answers are the same.

## Install

The Excel add-in is in this repository. It is in no package registry, so you build it from a checkout of the repository.
There are two add-ins. Both give the same formulas with the same names, `CHEMPROPS.<NAME>`. Load only one of them.

- **Office add-in** (this page): works in Excel on the web, on Mac and on Windows. It needs a local web server for the files. Choose this add-in when you do not use Windows desktop Excel.
- **XLL add-in**: works in 64-bit Excel for Windows only. It needs no web server and is faster on large sheets. Choose this add-in for large sheets on Windows. Its install steps are in [the XLL page](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel-xll.md).

Supported: Excel with custom functions and the shared runtime (Office add-in), or 64-bit Excel for Windows (XLL). The build needs Rust with the `wasm32-unknown-unknown` target and Node 22 or later.
There is no import line. After the add-in loads, the functions are in the cell formula `=CHEMPROPS.<NAME>(...)`.
Formula commas assume an English Excel locale. Other locales may use other separators.

### Build and load the Office add-in

These steps need a person at the keyboard. Sideloading requires an Excel
host with custom functions and shared runtime support, plus a trusted local
HTTPS server and certificate. The build does not install them.

1. Install the Rust target once with `rustup target add wasm32-unknown-unknown`.
2. Build the wasm module from the repository root and copy it to the location
   expected by the add-in builder:

   ```sh
   cargo build --offline --locked --release -j 2 --target wasm32-unknown-unknown -p ricemath-chem-props-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_chem_props_wasm.wasm target/wasm/ricemath_chem_props_wasm.wasm
   ```

3. Put the host JavaScript tools on PATH (see the tool install command in Technical notes), then build:

   ```sh
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build checks metadata and the manifest, compiles TypeScript, and copies
   resources. A missing wasm file prints SKIPPED; it must be present for use in Excel.
4. Serve `target/excel/dist` as the HTTPS root on `localhost:3000`. The placeholder
   URLs in `excel/manifest.xml` must resolve to that server, including
   `/excel/src/functions.html`, `/excel/src/register.js` and
   `/excel/generated/functions.json`. The wasm resource is
   `/excel/src/ricemath_chem_props_wasm.wasm`.
5. In Excel, choose **Insert > Add-ins > Upload My Add-in** and upload
   `target/excel/dist/manifest.xml`. Availability and wording depend on the host
   and your organization's add-in policy. Try `=CHEMPROPS.JOBACK_TB(100)`.

The build checks the manifest on your computer. To check the manifest online, run
`office-addin-manifest validate target/excel/dist/manifest.xml` with a validator that you install.
You must also test the sideload and the Excel host yourself.

## Quick start

Type this formula in a cell. It gives the normal boiling point in K of a chemical whose Joback group sum is 100.

```excel
=CHEMPROPS.JOBACK_TB(100)
```

```text
298.000000000
```

A wrong input gives a cell error. This formula gives `#NUM!`, because the sum must be greater than 0. Hover over the cell to read the reason.

```excel
=CHEMPROPS.CG_TC(0)
```

```text
#NUM!: invalid_input: sum: must be finite and greater than 0
```

## Functions

Every name uses the namespace `CHEMPROPS`, as in `=CHEMPROPS.JOBACK_TB(100)`.
All coefficients and contribution sums are inputs that you give. The add-in holds no property data.
A cell or a range holds the value. A range of cells (for example `{1,2,3}` or `A1:E1`) flattens in row order and must have the stated number of entries.
"Finite" means not NaN and not infinity. Temperatures are in K, pressures in Pa, molar masses in g/mol.

| Function | What it does |
|---|---|
| [`CHEMPROPS.IS_INCHIKEY`](#chempropsis_inchikey) | Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical. |
| [`CHEMPROPS.CG_TC`](#chempropscg_tc) | Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method. |
| [`CHEMPROPS.CG_PC`](#chempropscg_pc) | Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method. |
| [`CHEMPROPS.CG_VC`](#chempropscg_vc) | Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method. |
| [`CHEMPROPS.CG_TB`](#chempropscg_tb) | Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method. |
| [`CHEMPROPS.CG_TM`](#chempropscg_tm) | Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method. |
| [`CHEMPROPS.CG_OMEGA`](#chempropscg_omega) | Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method. |
| [`CHEMPROPS.RACKETT_VOLUME`](#chempropsrackett_volume) | Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid. |
| [`CHEMPROPS.RACKETT_VOLUME_REF`](#chempropsrackett_volume_ref) | Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature. |
| [`CHEMPROPS.COSTALD_VOLUME`](#chempropscostald_volume) | Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor. |
| [`CHEMPROPS.DIPPR_100`](#chempropsdippr_100) | Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature. |
| [`CHEMPROPS.DIPPR_101`](#chempropsdippr_101) | Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid. |
| [`CHEMPROPS.DIPPR_102`](#chempropsdippr_102) | Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature. |
| [`CHEMPROPS.DIPPR_104`](#chempropsdippr_104) | Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas. |
| [`CHEMPROPS.DIPPR_105`](#chempropsdippr_105) | Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit. |
| [`CHEMPROPS.DIPPR_106`](#chempropsdippr_106) | Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension. |
| [`CHEMPROPS.DIPPR_107`](#chempropsdippr_107) | Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form. |
| [`CHEMPROPS.GROUP_SUM`](#chempropsgroup_sum) | Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds. |
| [`CHEMPROPS.JOBACK_TB`](#chempropsjoback_tb) | Estimates the normal boiling point of a chemical from the groups in its molecule. |
| [`CHEMPROPS.JOBACK_TM`](#chempropsjoback_tm) | Estimates the melting point of a chemical from the groups in its molecule. |
| [`CHEMPROPS.JOBACK_TC`](#chempropsjoback_tc) | Estimates the critical temperature of a chemical. You need its boiling point and its group sum. |
| [`CHEMPROPS.JOBACK_PC`](#chempropsjoback_pc) | Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum. |
| [`CHEMPROPS.JOBACK_VC`](#chempropsjoback_vc) | Estimates the volume of one mole of a chemical at its critical point. |
| [`CHEMPROPS.JOBACK_HF`](#chempropsjoback_hf) | Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements. |
| [`CHEMPROPS.JOBACK_GF`](#chempropsjoback_gf) | Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements. |
| [`CHEMPROPS.JOBACK_HVAP`](#chempropsjoback_hvap) | Estimates the heat that turns one mole of liquid into gas at the normal boiling point. |
| [`CHEMPROPS.JOBACK_HFUS`](#chempropsjoback_hfus) | Estimates the heat that melts one mole of a solid at its melting point. |
| [`CHEMPROPS.JOBACK_CP`](#chempropsjoback_cp) | Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule. |
| [`CHEMPROPS.JOBACK_VISCOSITY`](#chempropsjoback_viscosity) | Estimates the viscosity of a liquid at a given temperature from the groups in its molecule. |
| [`CHEMPROPS.LYDERSEN_TC`](#chempropslydersen_tc) | Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum. |
| [`CHEMPROPS.LYDERSEN_PC`](#chempropslydersen_pc) | Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum. |
| [`CHEMPROPS.LYDERSEN_VC`](#chempropslydersen_vc) | Estimates the volume of one mole of a chemical at its critical point. |
| [`CHEMPROPS.NASA7_CP_R`](#chempropsnasa7_cp_r) | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range. |
| [`CHEMPROPS.NASA7_H_RT`](#chempropsnasa7_h_rt) | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries. |
| [`CHEMPROPS.NASA7_S_R`](#chempropsnasa7_s_r) | Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy. |
| [`CHEMPROPS.NASA9_CP_R`](#chempropsnasa9_cp_r) | Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers. |
| [`CHEMPROPS.NASA9_H_RT`](#chempropsnasa9_h_rt) | Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers. |
| [`CHEMPROPS.NASA9_S_R`](#chempropsnasa9_s_r) | Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers. |
| [`CHEMPROPS.SHOMATE_CP`](#chempropsshomate_cp) | Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers. |
| [`CHEMPROPS.SHOMATE_ENTHALPY`](#chempropsshomate_enthalpy) | Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`. |
| [`CHEMPROPS.SHOMATE_ENTROPY`](#chempropsshomate_entropy) | Tells you the entropy of one mole of an ideal gas at the temperature `t`. |
| [`CHEMPROPS.LETSOU_STIEL_VISCOSITY`](#chempropsletsou_stiel_viscosity) | Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor. |
| [`CHEMPROPS.CHAPMAN_ENSKOG_VISCOSITY`](#chempropschapman_enskog_viscosity) | Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule. |
| [`CHEMPROPS.SATO_RIEDEL_CONDUCTIVITY`](#chempropssato_riedel_conductivity) | Estimates how well a liquid carries heat. You need its critical and boiling temperatures. |
| [`CHEMPROPS.EUCKEN_CONDUCTIVITY`](#chempropseucken_conductivity) | Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity. |
| [`CHEMPROPS.EUCKEN_MODIFIED_CONDUCTIVITY`](#chempropseucken_modified_conductivity) | Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom. |
| [`CHEMPROPS.ANTOINE_PRESSURE`](#chempropsantoine_pressure) | Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid. |
| [`CHEMPROPS.ANTOINE_TEMPERATURE`](#chempropsantoine_temperature) | Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers. |
| [`CHEMPROPS.WAGNER_PRESSURE`](#chempropswagner_pressure) | Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit. |
| [`CHEMPROPS.WAGNER36_PRESSURE`](#chempropswagner36_pressure) | Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form. |
| [`CHEMPROPS.LEE_KESLER_PRESSURE`](#chempropslee_kesler_pressure) | Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers. |
| [`CHEMPROPS.AMBROSE_WALTON_PRESSURE`](#chempropsambrose_walton_pressure) | Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does. |
| [`CHEMPROPS.ACENTRIC_FACTOR`](#chempropsacentric_factor) | Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature. |
| [`CHEMPROPS.LEE_KESLER_ACENTRIC`](#chempropslee_kesler_acentric) | Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature. |
| [`CHEMPROPS.WATSON_ENTHALPY`](#chempropswatson_enthalpy) | Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature. |
| [`CHEMPROPS.PITZER_ENTHALPY`](#chempropspitzer_enthalpy) | Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor. |
| [`CHEMPROPS.RIEDEL_ENTHALPY`](#chempropsriedel_enthalpy) | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point. |
| [`CHEMPROPS.CHEN_ENTHALPY`](#chempropschen_enthalpy) | Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does. |
| [`CHEMPROPS.PARSE_RECORD`](#chempropsparse_record) | Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line. |
| [`CHEMPROPS.RECORD_EVAL`](#chempropsrecord_eval) | Works out the property of a record at a temperature. It picks the right equation from the form of the record. |
| [`CHEMPROPS.WAGNER_TEMPERATURE`](#chempropswagner_temperature) | Invert Wagner 2.5-5 vapor pressure for temperature by bracketed bisection. |
| [`CHEMPROPS.WAGNER36_TEMPERATURE`](#chempropswagner36_temperature) | Invert Wagner 3-6 vapor pressure for temperature by bracketed bisection. |
| [`CHEMPROPS.DIPPR_100_TEMPERATURE`](#chempropsdippr_100_temperature) | Invert DIPPR form 100 for temperature by bracketed bisection. |
| [`CHEMPROPS.DIPPR_101_TEMPERATURE`](#chempropsdippr_101_temperature) | Invert DIPPR form 101 for temperature by bracketed bisection. |
| [`CHEMPROPS.DIPPR_102_TEMPERATURE`](#chempropsdippr_102_temperature) | Invert DIPPR form 102 for temperature by bracketed bisection. |
| [`CHEMPROPS.DIPPR_104_TEMPERATURE`](#chempropsdippr_104_temperature) | Invert DIPPR form 104 for temperature by bracketed bisection. |
| [`CHEMPROPS.DIPPR_105_TEMPERATURE`](#chempropsdippr_105_temperature) | Invert DIPPR form 105 for temperature by bracketed bisection. |
| [`CHEMPROPS.DIPPR_106_TEMPERATURE`](#chempropsdippr_106_temperature) | Invert DIPPR form 106 for temperature by bracketed bisection. |
| [`CHEMPROPS.DIPPR_107_TEMPERATURE`](#chempropsdippr_107_temperature) | Invert DIPPR form 107 for temperature by bracketed bisection. |
| [`CHEMPROPS.KAY_TC`](#chempropskay_tc) | Combine mole-fraction-weighted critical temperature in K with Kay's rule. |
| [`CHEMPROPS.KAY_PC`](#chempropskay_pc) | Combine mole-fraction-weighted critical pressure in Pa with Kay's rule. |
| [`CHEMPROPS.KAY_OMEGA`](#chempropskay_omega) | Combine mole-fraction-weighted unitless acentric factor with Kay's rule. |
| [`CHEMPROPS.LORENTZ_SIGMA`](#chempropslorentz_sigma) | Combine two Lennard-Jones diameters with the Lorentz rule. |
| [`CHEMPROPS.BERTHELOT_EPSILON`](#chempropsberthelot_epsilon) | Combine two Lennard-Jones well depths with the Berthelot rule. |

### `CHEMPROPS.IS_INCHIKEY`

- **In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.
- **Call:** `=CHEMPROPS.IS_INCHIKEY(key)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `key` | text | none | Unitless text: 14 uppercase letters | a hyphen, 10 uppercase letters, a hyphen, one uppercase letter |

- **Result:** TRUE or FALSE (a logical value, no unit).
- **Errors:** `#NUM!`: It never fails. It gives false for a text of the wrong form. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.IS_INCHIKEY("AAAAAAAAAAAAAA-BBBBBBBBBB-C")
  ```

  ```text
  TRUE
  ```

- **Method:** The function checks the length and the character classes of the three parts of the key.

### `CHEMPROPS.CG_TC`

- **In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `=CHEMPROPS.CG_TC(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | Unitless contribution sum | finite and greater than zero |

- **Result:** A number (double precision). Critical temperature in K; negative or nonfinite results are errors.
- **Errors:** `#NUM!`: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.CG_TC(1.5)
  ```

  ```text
  73.4410841014
  ```

- **Method:** Constantinou-Gani: `181.128 ln(sum)`.

### `CHEMPROPS.CG_PC`

- **In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `=CHEMPROPS.CG_PC(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | Unitless contribution sum | finite |

- **Result:** A number (double precision). Critical pressure in Pa.
- **Errors:** `#NUM!`: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.CG_PC(1.2)
  ```

  ```text
  196201.575406
  ```

- **Method:** Constantinou-Gani: `(1 / (sum + 0.10022)² + 1.3705) * 1e5`.

### `CHEMPROPS.CG_VC`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- **Call:** `=CHEMPROPS.CG_VC(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). Critical volume in m^3/mol; negative or nonfinite results are errors.
- **Errors:** `#NUM!`: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.CG_VC(0.05)
  ```

  ```text
  0.0000456500000000
  ```

- **Method:** Constantinou-Gani: `(sum - 0.00435) * 1e-3`.

### `CHEMPROPS.CG_TB`

- **In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `=CHEMPROPS.CG_TB(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | Unitless contribution sum | finite and greater than zero |

- **Result:** A number (double precision). K.
- **Errors:** `#NUM!`: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.CG_TB(2)
  ```

  ```text
  141.650864672
  ```

- **Method:** Constantinou-Gani: `204.359 ln(sum)`.

### `CHEMPROPS.CG_TM`

- **In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `=CHEMPROPS.CG_TM(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | Unitless contribution sum | finite and greater than zero |

- **Result:** A number (double precision). K.
- **Errors:** `#NUM!`: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.CG_TM(2)
  ```

  ```text
  70.9955999689
  ```

- **Method:** Constantinou-Gani: `102.425 ln(sum)`.

### `CHEMPROPS.CG_OMEGA`

- **In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- **Call:** `=CHEMPROPS.CG_OMEGA(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | none | Unitless contribution sum | finite and greater than zero |

- **Result:** A number (double precision). Unitless acentric factor.
- **Errors:** `#NUM!`: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.CG_OMEGA(1.5)
  ```

  ```text
  0.388385989005
  ```

- **Method:** Constantinou-Gani: `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`.

### `CHEMPROPS.RACKETT_VOLUME`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.
- **Call:** `=CHEMPROPS.RACKETT_VOLUME(tc, pc, zra, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and greater than zero |
  | `pc` | number | Pa | Critical pressure in Pa | finite and greater than zero |
  | `zra` | number | none | Unitless Rackett factor | finite and greater than zero |
  | `t` | number | K | Temperature in K | finite, positive and at most tc |

- **Result:** A number (double precision). Molar volume in m^3/mol.
- **Errors:** `#NUM!`: An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.RACKETT_VOLUME(500,5000000,0.25,300)
  ```

  ```text
  0.0000715135765812
  ```

- **Method:** The Spencer-Danner form of the Rackett equation.

### `CHEMPROPS.RACKETT_VOLUME_REF`

- **In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.
- **Call:** `=CHEMPROPS.RACKETT_VOLUME_REF(tc, zra, t_ref, v_ref, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and greater than zero |
  | `zra` | number | none | Unitless Rackett factor | finite and greater than zero |
  | `t_ref` | number | K | Reference temperature in K | finite, positive and at most tc |
  | `v_ref` | number | m^3/mol | Reference volume in m^3/mol | finite and greater than zero |
  | `t` | number | K | Temperature in K | finite, positive and at most tc |

- **Result:** A number (double precision). Molar volume in m^3/mol.
- **Errors:** `#NUM!`: An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.RACKETT_VOLUME_REF(500,0.25,300,0.0001,350)
  ```

  ```text
  0.000108783902405
  ```

- **Method:** The Rackett equation, scaled by the known volume at the reference temperature.

### `CHEMPROPS.COSTALD_VOLUME`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.
- **Call:** `=CHEMPROPS.COSTALD_VOLUME(tc, v_star, omega, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and greater than zero |
  | `v_star` | number | m^3/mol | Characteristic volume in m^3/mol | finite and greater than zero |
  | `omega` | number | none | Unitless acentric factor | finite |
  | `t` | number | K | Temperature in K | finite and positive; 0.25 <= t/tc <= 0.95 |

- **Result:** A number (double precision). Molar volume in m^3/mol.
- **Errors:** `#NUM!`: An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.COSTALD_VOLUME(500,0.0002,0.3,300)
  ```

  ```text
  0.0000719365140855
  ```

- **Method:** The COSTALD equation of Hankinson and Thomson.

### `CHEMPROPS.DIPPR_100`

- **In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.
- **Call:** `=CHEMPROPS.DIPPR_100(c, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of cells | caller units | Caller coefficients in caller units | 5 finite entries in row order |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Property in the caller coefficients' units.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_100({1,2,3,4,5},2)
  ```

  ```text
  129.000000000
  ```

- **Method:** DIPPR form 100, `A + B t + C t² + D t³ + E t⁴`.

### `CHEMPROPS.DIPPR_101`

- **In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.
- **Call:** `=CHEMPROPS.DIPPR_101(c, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of cells | caller units | Caller coefficients in caller units | 5 finite entries in row order |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Property in the caller coefficients' units.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_101({70,-5000,-7,0.00001,2},300)
  ```

  ```text
  1634513.90245
  ```

- **Method:** DIPPR form 101, `exp(A + B / t + C ln t + D t^E)`.

### `CHEMPROPS.DIPPR_102`

- **In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.
- **Call:** `=CHEMPROPS.DIPPR_102(c, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of cells | caller units | Caller coefficients in caller units | 4 finite entries in row order |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Property in the caller coefficients' units.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_102({1,0.5,100,50},300)
  ```

  ```text
  12.9849706523
  ```

- **Method:** DIPPR form 102, `A t^B / (1 + C / t + D / t²)`.

### `CHEMPROPS.DIPPR_104`

- **In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.
- **Call:** `=CHEMPROPS.DIPPR_104(c, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of cells | caller units | Caller coefficients in caller units | 5 finite entries in row order |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Property in the caller coefficients' units.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_104({1,2,3,4,5},300)
  ```

  ```text
  1.00666677778
  ```

- **Method:** DIPPR form 104, `A + B / t + C / t³ + D / t⁸ + E / t⁹`.

### `CHEMPROPS.DIPPR_105`

- **In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.
- **Call:** `=CHEMPROPS.DIPPR_105(c, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of cells | caller units | Caller coefficients in caller units | 4 finite entries in row order. B and C must be positive |
  | `t` | number | K | Temperature in K | finite and positive; at most C |

- **Result:** A number (double precision). Property in the caller coefficients' units.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_105({2,0.3,500,0.28},400)
  ```

  ```text
  14.3580932054
  ```

- **Method:** DIPPR form 105, `A / B^(1 + (1 - t / C)^D)`.

### `CHEMPROPS.DIPPR_106`

- **In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.
- **Call:** `=CHEMPROPS.DIPPR_106(c, tc, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of cells | caller units | Caller coefficients in caller units | 5 finite entries in row order |
  | `tc` | number | K | Critical temperature in K | finite and greater than zero |
  | `t` | number | K | Temperature in K | finite and positive; at most tc |

- **Result:** A number (double precision). Property in the caller coefficients' units.
- **Errors:** `#NUM!`: A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_106({1,0.38,0,0,0},500,300)
  ```

  ```text
  0.705964392642
  ```

- **Method:** DIPPR form 106, `A (1 - tr)^(B + C tr + D tr² + E tr³)` with `tr = t / tc`.

### `CHEMPROPS.DIPPR_107`

- **In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.
- **Call:** `=CHEMPROPS.DIPPR_107(c, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of cells | caller units | Caller coefficients in caller units | 5 finite entries in row order. C and E must be positive |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Property in the caller coefficients' units.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_107({1,2,100,3,200},300)
  ```

  ```text
  3.80802881487
  ```

- **Method:** DIPPR form 107, with a `sinh` term and a `cosh` term.

### `CHEMPROPS.GROUP_SUM`

- **In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.
- **Call:** `=CHEMPROPS.GROUP_SUM(counts, values)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `counts` | range of cells | none | Unitless finite nonnegative counts; fractions and empty ranges allowed | none stated |
  | `values` | range of cells | caller units | Finite contributions in method units | same flattened length as counts |

- **Result:** A number (double precision). Sum in the contribution units.
- **Errors:** `#NUM!`: A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.GROUP_SUM({1,2,0},{10,20,30})
  ```

  ```text
  50.0000000000
  ```

- **Method:** The sum of `counts[k] * values[k]`, added in order.

### `CHEMPROPS.JOBACK_TB`

- **In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.
- **Call:** `=CHEMPROPS.JOBACK_TB(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). K.
- **Errors:** `#NUM!`: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.JOBACK_TB(100)
  ```

  ```text
  298.000000000
  ```

- **Method:** Joback: `198 + sum`.

### `CHEMPROPS.JOBACK_TM`

- **In plain words:** Estimates the melting point of a chemical from the groups in its molecule.
- **Call:** `=CHEMPROPS.JOBACK_TM(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). K.
- **Errors:** `#NUM!`: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.JOBACK_TM(100)
  ```

  ```text
  222.500000000
  ```

- **Method:** Joback: `122.5 + sum`.

### `CHEMPROPS.JOBACK_TC`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.
- **Call:** `=CHEMPROPS.JOBACK_TC(tb, sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tb` | number | K | Boiling temperature in K | finite and greater than zero |
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). K.
- **Errors:** `#NUM!`: `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.JOBACK_TC(350,0.1)
  ```

  ```text
  521.998508576
  ```

- **Method:** Joback: `tb / (0.584 + 0.965 sum - sum²)`.

### `CHEMPROPS.JOBACK_PC`

- **In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.
- **Call:** `=CHEMPROPS.JOBACK_PC(atoms, sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `atoms` | number | none | Unitless atom count | finite and greater than zero |
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). Pa.
- **Errors:** `#NUM!`: `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.JOBACK_PC(10,0.5)
  ```

  ```text
  793493.354493
  ```

- **Method:** Joback: `1e5 / (0.113 + 0.0032 atoms - sum)²`.

### `CHEMPROPS.JOBACK_VC`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `=CHEMPROPS.JOBACK_VC(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). M^3/mol.
- **Errors:** `#NUM!`: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.JOBACK_VC(100)
  ```

  ```text
  0.000117500000000
  ```

- **Method:** Joback: `(17.5 + sum) * 1e-6`.

### `CHEMPROPS.JOBACK_HF`

- **In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- **Call:** `=CHEMPROPS.JOBACK_HF(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). J/mol.
- **Errors:** `#NUM!`: `sum` is not finite, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.JOBACK_HF(-100)
  ```

  ```text
  -31710.0000000
  ```

- **Method:** Joback: `(68.29 + sum) * 1e3`.

### `CHEMPROPS.JOBACK_GF`

- **In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.
- **Call:** `=CHEMPROPS.JOBACK_GF(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). J/mol.
- **Errors:** `#NUM!`: `sum` is not finite, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.JOBACK_GF(-50)
  ```

  ```text
  3880.00000000
  ```

- **Method:** Joback: `(53.88 + sum) * 1e3`.

### `CHEMPROPS.JOBACK_HVAP`

- **In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- **Call:** `=CHEMPROPS.JOBACK_HVAP(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). J/mol.
- **Errors:** `#NUM!`: `sum` is not finite, or the result is below 0 or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.JOBACK_HVAP(20)
  ```

  ```text
  35300.0000000
  ```

- **Method:** Joback: `(15.30 + sum) * 1e3`.

### `CHEMPROPS.JOBACK_HFUS`

- **In plain words:** Estimates the heat that melts one mole of a solid at its melting point.
- **Call:** `=CHEMPROPS.JOBACK_HFUS(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). J/mol.
- **Errors:** `#NUM!`: `sum` is not finite, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.JOBACK_HFUS(10)
  ```

  ```text
  9120.00000000
  ```

- **Method:** Joback: `(-0.88 + sum) * 1e3`.

### `CHEMPROPS.JOBACK_CP`

- **In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.
- **Call:** `=CHEMPROPS.JOBACK_CP(sums, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sums` | range of cells | caller units | Four finite contribution sums in the method's units | in row order |
  | `t` | number | K | Temperature in K | finite and greater than zero |

- **Result:** A number (double precision). J/(mol K).
- **Errors:** `#NUM!`: A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.JOBACK_CP({1,2,3,4},300)
  ```

  ```text
  108270596.442
  ```

- **Method:** Joback: a polynomial of the third degree in the temperature.

### `CHEMPROPS.JOBACK_VISCOSITY`

- **In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.
- **Call:** `=CHEMPROPS.JOBACK_VISCOSITY(mw, sums, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | number | g/mol | Molar mass in g/mol | finite and greater than zero |
  | `sums` | range of cells | caller units | Two finite contribution sums in the method's units | in row order |
  | `t` | number | K | Temperature in K | finite and greater than zero |

- **Result:** A number (double precision). Pa s.
- **Errors:** `#NUM!`: An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.JOBACK_VISCOSITY(100,{1,2},300)
  ```

  ```text
  0.00137923012763
  ```

- **Method:** Joback: `mw * exp((s0 - 597.82) / t + s1 - 11.202)`.

### `CHEMPROPS.LYDERSEN_TC`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.
- **Call:** `=CHEMPROPS.LYDERSEN_TC(tb, sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tb` | number | K | Boiling temperature in K | finite and greater than zero |
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). K.
- **Errors:** `#NUM!`: An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.LYDERSEN_TC(350,1.2)
  ```

  ```text
  1070.33639144
  ```

- **Method:** Lydersen: `tb / (0.567 + sum - sum²)`.

### `CHEMPROPS.LYDERSEN_PC`

- **In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.
- **Call:** `=CHEMPROPS.LYDERSEN_PC(mw, sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | number | g/mol | Molar mass in g/mol | finite and greater than zero |
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). Pa.
- **Errors:** `#NUM!`: An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.LYDERSEN_PC(100,1)
  ```

  ```text
  5642960.57028
  ```

- **Method:** Lydersen: `101325 mw / (0.34 + sum)²`.

### `CHEMPROPS.LYDERSEN_VC`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:** `=CHEMPROPS.LYDERSEN_VC(sum)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | number | caller units | Contribution sum in the method's units | finite |

- **Result:** A number (double precision). M^3/mol.
- **Errors:** `#NUM!`: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.LYDERSEN_VC(100)
  ```

  ```text
  0.000140000000000
  ```

- **Method:** Lydersen: `(40 + sum) * 1e-6`.

### `CHEMPROPS.NASA7_CP_R`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.
- **Call:** `=CHEMPROPS.NASA7_CP_R(a, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | caller units | 7 finite caller coefficients in row order; caller selects temperature range | none stated |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Unitless.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.NASA7_CP_R({3,0.001,0,0,0,-1000,2},300)
  ```

  ```text
  3.30000000000
  ```

- **Method:** The NASA 7-term polynomial for heat capacity.

### `CHEMPROPS.NASA7_H_RT`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.
- **Call:** `=CHEMPROPS.NASA7_H_RT(a, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | caller units | 7 finite caller coefficients in row order; caller selects temperature range | none stated |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Unitless.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.NASA7_H_RT({3,0.001,0,0,0,-1000,2},300)
  ```

  ```text
  -0.183333333333
  ```

- **Method:** The NASA 7-term polynomial for enthalpy.

### `CHEMPROPS.NASA7_S_R`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.
- **Call:** `=CHEMPROPS.NASA7_S_R(a, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | caller units | 7 finite caller coefficients in row order; caller selects temperature range | none stated |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Unitless.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.NASA7_S_R({3,0.001,0,0,0,-1000,2},300)
  ```

  ```text
  19.4113474240
  ```

- **Method:** The NASA 7-term polynomial for entropy.

### `CHEMPROPS.NASA9_CP_R`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `=CHEMPROPS.NASA9_CP_R(a, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | caller units | 9 finite caller coefficients in row order; caller selects temperature range | none stated |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Unitless.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.NASA9_CP_R({0,0,3,0.001,0,0,0,-1000,2},300)
  ```

  ```text
  3.30000000000
  ```

- **Method:** The NASA 9-term polynomial for heat capacity.

### `CHEMPROPS.NASA9_H_RT`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.
- **Call:** `=CHEMPROPS.NASA9_H_RT(a, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | caller units | 9 finite caller coefficients in row order; caller selects temperature range | none stated |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Unitless.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.NASA9_H_RT({0,0,3,0.001,0,0,0,-1000,2},300)
  ```

  ```text
  -0.183333333333
  ```

- **Method:** The NASA 9-term polynomial for enthalpy.

### `CHEMPROPS.NASA9_S_R`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:** `=CHEMPROPS.NASA9_S_R(a, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | caller units | 9 finite caller coefficients in row order; caller selects temperature range | none stated |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Unitless.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.NASA9_S_R({0,0,3,0.001,0,0,0,-1000,2},300)
  ```

  ```text
  19.4113474240
  ```

- **Method:** The NASA 9-term polynomial for entropy.

### `CHEMPROPS.SHOMATE_CP`

- **In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.
- **Call:** `=CHEMPROPS.SHOMATE_CP(c, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of cells | caller units | 8 finite caller coefficients A | B, C, D, E, F, G, H in form units, row order |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). J/(mol K).
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.SHOMATE_CP({30,5,1,0.1,0.01,-10,200,-5},500)
  ```

  ```text
  32.8025000000
  ```

- **Method:** The Shomate equation for heat capacity, with `t / 1000` as the variable.

### `CHEMPROPS.SHOMATE_ENTHALPY`

- **In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.
- **Call:** `=CHEMPROPS.SHOMATE_ENTHALPY(c, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of cells | caller units | 8 finite caller coefficients A | B, C, D, E, F, G, H in form units, row order |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). KJ/mol.
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.SHOMATE_ENTHALPY({30,5,1,0.1,0.01,-10,200,-5},500)
  ```

  ```text
  10.6482291667
  ```

- **Method:** The Shomate equation for enthalpy.

### `CHEMPROPS.SHOMATE_ENTROPY`

- **In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.
- **Call:** `=CHEMPROPS.SHOMATE_ENTROPY(c, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | range of cells | caller units | 8 finite caller coefficients A | B, C, D, E, F, G, H in form units, row order |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). J/(mol K).
- **Errors:** `#NUM!`: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.SHOMATE_ENTROPY({30,5,1,0.1,0.01,-10,200,-5},500)
  ```

  ```text
  181.814751250
  ```

- **Method:** The Shomate equation for entropy.

### `CHEMPROPS.LETSOU_STIEL_VISCOSITY`

- **In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.
- **Call:** `=CHEMPROPS.LETSOU_STIEL_VISCOSITY(tc, pc, omega, mw, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and positive |
  | `pc` | number | Pa | Critical pressure in Pa | finite and positive |
  | `omega` | number | none | Unitless acentric factor | finite |
  | `mw` | number | g/mol | Molar mass in g/mol | finite and positive |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Pa s.
- **Errors:** `#NUM!`: An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method). Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.LETSOU_STIEL_VISCOSITY(500,5000000,0.3,100,400)
  ```

  ```text
  0.000180031525126
  ```

- **Method:** The Letsou-Stiel correlation with the reduced temperature.

### `CHEMPROPS.CHAPMAN_ENSKOG_VISCOSITY`

- **In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.
- **Call:** `=CHEMPROPS.CHAPMAN_ENSKOG_VISCOSITY(mw, sigma, eps_k, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | number | g/mol | Molar mass in g/mol | finite and positive |
  | `sigma` | number | angstrom | Collision diameter in angstrom | finite and positive |
  | `eps_k` | number | K | Collision energy divided by k in K | finite and positive |
  | `t` | number | K | Temperature in K | finite and positive |

- **Result:** A number (double precision). Pa s.
- **Errors:** `#NUM!`: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.CHAPMAN_ENSKOG_VISCOSITY(28,3.7,90,300)
  ```

  ```text
  0.0000176645938472
  ```

- **Method:** The Chapman-Enskog equation with the collision integral of Neufeld.

### `CHEMPROPS.SATO_RIEDEL_CONDUCTIVITY`

- **In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.
- **Call:** `=CHEMPROPS.SATO_RIEDEL_CONDUCTIVITY(tc, tb, mw, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and positive |
  | `tb` | number | K | Boiling temperature in K | finite, positive and less than tc |
  | `mw` | number | g/mol | Molar mass in g/mol | finite and positive |
  | `t` | number | K | Temperature in K | finite and positive. At most tc |

- **Result:** A number (double precision). W/(m K).
- **Errors:** `#NUM!`: An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.SATO_RIEDEL_CONDUCTIVITY(500,350,100,300)
  ```

  ```text
  0.128581954152
  ```

- **Method:** The Sato-Riedel correlation.

### `CHEMPROPS.EUCKEN_CONDUCTIVITY`

- **In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
- **Call:** `=CHEMPROPS.EUCKEN_CONDUCTIVITY(mw, cv, eta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | number | g/mol | Molar mass in g/mol | finite and positive |
  | `cv` | number | J/(mol K) | Heat capacity in J/(mol K) | finite and positive |
  | `eta` | number | Pa s | Viscosity in Pa s | finite and positive |

- **Result:** A number (double precision). W/(m K).
- **Errors:** `#NUM!`: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.EUCKEN_CONDUCTIVITY(28,20,0.00001)
  ```

  ```text
  0.0138241217467
  ```

- **Method:** The Eucken relation, `k = eta (cv + 2.25 R) / M`.

### `CHEMPROPS.EUCKEN_MODIFIED_CONDUCTIVITY`

- **In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.
- **Call:** `=CHEMPROPS.EUCKEN_MODIFIED_CONDUCTIVITY(mw, cv, eta)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | number | g/mol | Molar mass in g/mol | finite and positive |
  | `cv` | number | J/(mol K) | Heat capacity in J/(mol K) | finite and positive |
  | `eta` | number | Pa s | Viscosity in Pa s | finite and positive |

- **Result:** A number (double precision). W/(m K).
- **Errors:** `#NUM!`: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.EUCKEN_MODIFIED_CONDUCTIVITY(28,20,0.00001)
  ```

  ```text
  0.0146844995836
  ```

- **Method:** The modified Eucken relation, `k = eta (1.32 cv + 1.77 R) / M`.

### `CHEMPROPS.ANTOINE_PRESSURE`

- **In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.
- **Call:** `=CHEMPROPS.ANTOINE_PRESSURE(a, b, c, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | caller units | Base-10 fit coefficient | finite and unitless |
  | `b` | number | caller units | Base-10 fit coefficient in fit temperature units | finite; negative allowed |
  | `c` | range of cells | caller units | Temperature offset in fit units | finite |
  | `t` | number | caller units | Temperature in fit units | finite; t + c > 0 |

- **Result:** A number (double precision). Pressure in fit units.
- **Errors:** `#NUM!`: An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.ANTOINE_PRESSURE(8,1500,-40,300)
  ```

  ```text
  170.125427985
  ```

- **Method:** The base-10 Antoine equation, `log10(p) = a - b / (t + c)`.

### `CHEMPROPS.ANTOINE_TEMPERATURE`

- **In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.
- **Call:** `=CHEMPROPS.ANTOINE_TEMPERATURE(a, b, c, p)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | range of cells | caller units | Base-10 fit coefficient | finite and unitless |
  | `b` | number | caller units | Base-10 fit coefficient in fit temperature units | finite; negative allowed |
  | `c` | range of cells | caller units | Temperature offset in fit units | finite |
  | `p` | number | caller units | Pressure in fit units | finite and positive; b/(a-log10(p)) > 0 |

- **Result:** A number (double precision). Temperature in fit units.
- **Errors:** `#NUM!`: An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.ANTOINE_TEMPERATURE(8,1500,-40,170)
  ```

  ```text
  299.985565525
  ```

- **Method:** The Antoine equation solved for the temperature, `t = b / (a - log10(p)) - c`.

### `CHEMPROPS.WAGNER_PRESSURE`

- **In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.
- **Call:** `=CHEMPROPS.WAGNER_PRESSURE(coef, tc, pc, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coef` | range of cells | caller units | 4 finite unitless caller coefficients A | B, C, D in row order |
  | `tc` | number | K | Critical temperature in K | finite and positive |
  | `pc` | number | Pa | Critical pressure in Pa | finite and positive |
  | `t` | number | K | Temperature in K | finite and positive. At most tc |

- **Result:** A number (double precision). Pa.
- **Errors:** `#NUM!`: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.WAGNER_PRESSURE({-7,1.5,-2.5,-3},500,5000000,400)
  ```

  ```text
  970485.624752
  ```

- **Method:** The Wagner equation with the powers 1, 1.5, 2.5 and 5 of the distance from the critical point.

### `CHEMPROPS.WAGNER36_PRESSURE`

- **In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.
- **Call:** `=CHEMPROPS.WAGNER36_PRESSURE(coef, tc, pc, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coef` | range of cells | caller units | 4 finite unitless caller coefficients A | B, C, D in row order |
  | `tc` | number | K | Critical temperature in K | finite and positive |
  | `pc` | number | Pa | Critical pressure in Pa | finite and positive |
  | `t` | number | K | Temperature in K | finite and positive. At most tc |

- **Result:** A number (double precision). Pa.
- **Errors:** `#NUM!`: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.WAGNER36_PRESSURE({-7,1.5,-2.5,-3},500,5000000,400)
  ```

  ```text
  1001904.82262
  ```

- **Method:** The Wagner equation with the powers 1, 1.5, 3 and 6 of the distance from the critical point.

### `CHEMPROPS.LEE_KESLER_PRESSURE`

- **In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.
- **Call:** `=CHEMPROPS.LEE_KESLER_PRESSURE(tc, pc, omega, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and positive |
  | `pc` | number | Pa | Critical pressure in Pa | finite and positive |
  | `omega` | number | none | Unitless acentric factor | finite |
  | `t` | number | K | Temperature in K | finite and positive. At most tc |

- **Result:** A number (double precision). Pa.
- **Errors:** `#NUM!`: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.LEE_KESLER_PRESSURE(500,5000000,0.3,400)
  ```

  ```text
  884069.123019
  ```

- **Method:** The Lee-Kesler corresponding-states equation, with the reduced temperature and the acentric factor.

### `CHEMPROPS.AMBROSE_WALTON_PRESSURE`

- **In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.
- **Call:** `=CHEMPROPS.AMBROSE_WALTON_PRESSURE(tc, pc, omega, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and positive |
  | `pc` | number | Pa | Critical pressure in Pa | finite and positive |
  | `omega` | number | none | Unitless acentric factor | finite |
  | `t` | number | K | Temperature in K | finite and positive. At most tc |

- **Result:** A number (double precision). Pa.
- **Errors:** `#NUM!`: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.AMBROSE_WALTON_PRESSURE(500,5000000,0.3,400)
  ```

  ```text
  878621.638557
  ```

- **Method:** The Ambrose-Walton corresponding-states equation.

### `CHEMPROPS.ACENTRIC_FACTOR`

- **In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.
- **Call:** `=CHEMPROPS.ACENTRIC_FACTOR(pc, psat)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pc` | number | Pa | Critical pressure in Pa | finite and positive |
  | `psat` | number | Pa | Saturation pressure at 0.7 tc in Pa | finite and positive |

- **Result:** A number (double precision). Unitless.
- **Errors:** `#NUM!`: `pc` or `psat` is not finite or is 0 or less. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.ACENTRIC_FACTOR(5000000,500000)
  ```

  ```text
  0.00000000000
  ```

- **Method:** The definition, `omega = -log10(psat / pc) - 1`.

### `CHEMPROPS.LEE_KESLER_ACENTRIC`

- **In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.
- **Call:** `=CHEMPROPS.LEE_KESLER_ACENTRIC(tc, pc, tb)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and positive |
  | `pc` | number | Pa | Critical pressure in Pa | finite and positive |
  | `tb` | number | K | Boiling temperature at 101325 Pa in K | finite, positive and less than tc |

- **Result:** A number (double precision). Unitless.
- **Errors:** `#NUM!`: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.LEE_KESLER_ACENTRIC(500,5000000,350)
  ```

  ```text
  0.693287576342
  ```

- **Method:** The Lee-Kesler equation solved for the acentric factor at the normal boiling point.

### `CHEMPROPS.WATSON_ENTHALPY`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.
- **Call:** `=CHEMPROPS.WATSON_ENTHALPY(tc, t_ref, h_ref, n, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and positive |
  | `t_ref` | number | K | Reference temperature in K | finite, positive and less than tc |
  | `h_ref` | number | caller units | Reference enthalpy in caller units | finite and positive |
  | `n` | number | none | Unitless exponent | finite and positive |
  | `t` | number | K | Temperature in K | finite and positive. At most tc |

- **Result:** A number (double precision). Enthalpy in h_ref units.
- **Errors:** `#NUM!`: An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.WATSON_ENTHALPY(500,300,30000,0.38,400)
  ```

  ```text
  23053.1277193
  ```

- **Method:** The Watson scaling law, `h = h_ref ((tc - t) / (tc - t_ref))^n`.

### `CHEMPROPS.PITZER_ENTHALPY`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.
- **Call:** `=CHEMPROPS.PITZER_ENTHALPY(tc, omega, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and positive |
  | `omega` | number | none | Unitless acentric factor | finite |
  | `t` | number | K | Temperature in K | finite and positive. At most tc |

- **Result:** A number (double precision). J/mol.
- **Errors:** `#NUM!`: An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.PITZER_ENTHALPY(500,0.2,300)
  ```

  ```text
  27274.7368849
  ```

- **Method:** The Pitzer corresponding-states equation.

### `CHEMPROPS.RIEDEL_ENTHALPY`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.
- **Call:** `=CHEMPROPS.RIEDEL_ENTHALPY(tc, pc, tb)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and positive |
  | `pc` | number | Pa | Critical pressure in Pa | finite and positive |
  | `tb` | number | K | Boiling temperature in K | finite, positive and less than tc |

- **Result:** A number (double precision). J/mol.
- **Errors:** `#NUM!`: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.RIEDEL_ENTHALPY(500,5000000,350)
  ```

  ```text
  40090.9379648
  ```

- **Method:** The Riedel equation.

### `CHEMPROPS.CHEN_ENTHALPY`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.
- **Call:** `=CHEMPROPS.CHEN_ENTHALPY(tc, pc, tb)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | number | K | Critical temperature in K | finite and positive |
  | `pc` | number | Pa | Critical pressure in Pa | finite and positive |
  | `tb` | number | K | Boiling temperature in K | finite, positive and less than tc |

- **Result:** A number (double precision). J/mol.
- **Errors:** `#NUM!`: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.CHEN_ENTHALPY(500,5000000,350)
  ```

  ```text
  38615.7018848
  ```

- **Method:** The Chen equation.

### `CHEMPROPS.PARSE_RECORD`

- **In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.
- **Call:** `=CHEMPROPS.PARSE_RECORD(line)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `line` | text | caller units | Text name;inchikey;cid;property;form;tmin;tmax;coefficients; positive K bounds with tmax > tmin | finite form coefficients |

- **Result:** A row of 13 cells: present, form, count, tmin (K), tmax (K), then c0 to c7 (form units). An empty or comment line gives present = 0.
- **Errors:** `#NUM!`: The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number. Correct the input that the message names.
- **Example:**

  ```excel
  =CHEMPROPS.PARSE_RECORD("invented;;;cp;dippr100;200;600;1 2 3 4 5")
  ```

  ```text
  1.00000000000 | 3.00000000000 | 5.00000000000 | 200.000000000 | 600.000000000 | 1.00000000000 | 2.00000000000 | 3.00000000000 | 4.00000000000 | 5.00000000000 | 0.00000000000 | 0.00000000000 | 0.00000000000
  ```

- **Method:** The function splits the line, checks each field in order and keeps the coefficients in the record.

### `CHEMPROPS.RECORD_EVAL`

- **In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.
- **Call:** `=CHEMPROPS.RECORD_EVAL(record, t)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `record` | range of cells | caller units | Numeric 13-cell row from PARSE_RECORD; present = 1 | form integer 0-11, count integer 0-8, positive K bounds, finite coefficients in form units |
  | `t` | number | K | Temperature in K | finite, positive and within inclusive record bounds |

- **Result:** A number (double precision). Property in the record form's units.
- **Errors:** `#NUM!`: `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails. Correct the input that the message names. `#VALUE!`: a range has the wrong number of entries or holds text. Give the stated count of numbers.
- **Example:**

  ```excel
  =CHEMPROPS.RECORD_EVAL({1,3,5,200,600,1,2,3,4,5,0,0,0},300)
  ```

  ```text
  40608270601.0
  ```

- **Method:** The function calls the function of the form of the record (Antoine, Wagner, DIPPR, NASA 7 or Shomate).

### `CHEMPROPS.WAGNER_TEMPERATURE`

- **Call:** `=CHEMPROPS.WAGNER_TEMPERATURE(coef, tc, pc, p, t_lo, t_hi)`
- **In plain words:** Invert Wagner 2.5-5 vapor pressure for temperature by bracketed bisection.
- **Inputs:**

  - `coef`: 4 finite unitless caller coefficients A, B, C, D in row order.
  - `tc`: Critical temperature in K, finite and positive.
  - `pc`: Critical pressure in Pa, finite and positive.
  - `p`: Pressure in Pa, finite and positive.
  - `t_lo`: Lower bracket temperature in K, finite and positive.
  - `t_hi`: Upper bracket temperature in K, finite, above t_lo and at most tc.

- **Result:** Temperature in K.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. The finite positive temperature bounds must increase and bracket the requested property; critical-temperature forms require the upper bound at most the critical temperature. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.WAGNER_TEMPERATURE({-6.9,1.2,-1.5,-1.8},450.0,3000000.0,1870189.3113367215,200.0,450.0)
  ```

  ```text
  420.000000000
  ```

### `CHEMPROPS.WAGNER36_TEMPERATURE`

- **Call:** `=CHEMPROPS.WAGNER36_TEMPERATURE(coef, tc, pc, p, t_lo, t_hi)`
- **In plain words:** Invert Wagner 3-6 vapor pressure for temperature by bracketed bisection.
- **Inputs:**

  - `coef`: 4 finite unitless caller coefficients A, B, C, D in row order.
  - `tc`: Critical temperature in K, finite and positive.
  - `pc`: Critical pressure in Pa, finite and positive.
  - `p`: Pressure in Pa, finite and positive.
  - `t_lo`: Lower bracket temperature in K, finite and positive.
  - `t_hi`: Upper bracket temperature in K, finite, above t_lo and at most tc.

- **Result:** Temperature in K.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. The finite positive temperature bounds must increase and bracket the requested property; critical-temperature forms require the upper bound at most the critical temperature. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.WAGNER36_TEMPERATURE({-7.8,1.6,-2.1,-2.9},560.0,4500000.0,417299.976802671,200.0,450.0)
  ```

  ```text
  420.000000000
  ```

### `CHEMPROPS.DIPPR_100_TEMPERATURE`

- **Call:** `=CHEMPROPS.DIPPR_100_TEMPERATURE(c, y, t_lo, t_hi)`
- **In plain words:** Invert DIPPR form 100 for temperature by bracketed bisection.
- **Inputs:**

  - `c`: 5 finite caller coefficients in row order, in the caller's units.
  - `y`: Property value in the caller coefficients' units, finite.
  - `t_lo`: Lower bracket temperature in K, finite and positive.
  - `t_hi`: Upper bracket temperature in K, finite and above t_lo.

- **Result:** Temperature in K.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. The finite positive temperature bounds must increase and bracket the requested property; critical-temperature forms require the upper bound at most the critical temperature. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_100_TEMPERATURE({1.0,0.5,0.001,0.0,0.0},387.4,200.0,450.0)
  ```

  ```text
  420.000000000
  ```

### `CHEMPROPS.DIPPR_101_TEMPERATURE`

- **Call:** `=CHEMPROPS.DIPPR_101_TEMPERATURE(c, y, t_lo, t_hi)`
- **In plain words:** Invert DIPPR form 101 for temperature by bracketed bisection.
- **Inputs:**

  - `c`: 5 finite caller coefficients in row order, in the caller's units.
  - `y`: Property value in the caller coefficients' units, finite.
  - `t_lo`: Lower bracket temperature in K, finite and positive.
  - `t_hi`: Upper bracket temperature in K, finite and above t_lo.

- **Result:** Temperature in K.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. The finite positive temperature bounds must increase and bracket the requested property; critical-temperature forms require the upper bound at most the critical temperature. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_101_TEMPERATURE({1.0,-100.0,0.0,0.0,0.0},2.1423530090066136,200.0,450.0)
  ```

  ```text
  420.000000000
  ```

### `CHEMPROPS.DIPPR_102_TEMPERATURE`

- **Call:** `=CHEMPROPS.DIPPR_102_TEMPERATURE(c, y, t_lo, t_hi)`
- **In plain words:** Invert DIPPR form 102 for temperature by bracketed bisection.
- **Inputs:**

  - `c`: 4 finite caller coefficients in row order, in the caller's units.
  - `y`: Property value in the caller coefficients' units, finite.
  - `t_lo`: Lower bracket temperature in K, finite and positive.
  - `t_hi`: Upper bracket temperature in K, finite and above t_lo.

- **Result:** Temperature in K.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. The finite positive temperature bounds must increase and bracket the requested property; critical-temperature forms require the upper bound at most the critical temperature. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_102_TEMPERATURE({0.5,0.8,20.0,0.0},59.89161864199581,200.0,450.0)
  ```

  ```text
  420.000000000
  ```

### `CHEMPROPS.DIPPR_104_TEMPERATURE`

- **Call:** `=CHEMPROPS.DIPPR_104_TEMPERATURE(c, y, t_lo, t_hi)`
- **In plain words:** Invert DIPPR form 104 for temperature by bracketed bisection.
- **Inputs:**

  - `c`: 5 finite caller coefficients in row order, in the caller's units.
  - `y`: Property value in the caller coefficients' units, finite.
  - `t_lo`: Lower bracket temperature in K, finite and positive.
  - `t_hi`: Upper bracket temperature in K, finite and above t_lo.

- **Result:** Temperature in K.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. The finite positive temperature bounds must increase and bracket the requested property; critical-temperature forms require the upper bound at most the critical temperature. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_104_TEMPERATURE({1.0,100.0,0.0,0.0,0.0},1.2380952380952381,200.0,450.0)
  ```

  ```text
  420.000000000
  ```

### `CHEMPROPS.DIPPR_105_TEMPERATURE`

- **Call:** `=CHEMPROPS.DIPPR_105_TEMPERATURE(c, y, t_lo, t_hi)`
- **In plain words:** Invert DIPPR form 105 for temperature by bracketed bisection.
- **Inputs:**

  - `c`: 4 finite caller coefficients in row order, in the caller's units.
  - `y`: Property value in the caller coefficients' units, finite.
  - `t_lo`: Lower bracket temperature in K, finite and positive.
  - `t_hi`: Upper bracket temperature in K, finite and above t_lo.

- **Result:** Temperature in K.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. The finite positive temperature bounds must increase and bracket the requested property; critical-temperature forms require the upper bound at most the critical temperature. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_105_TEMPERATURE({1.0,0.25,600.0,0.3},10.50999883210495,200.0,450.0)
  ```

  ```text
  420.000000000
  ```

### `CHEMPROPS.DIPPR_106_TEMPERATURE`

- **Call:** `=CHEMPROPS.DIPPR_106_TEMPERATURE(c, tc, y, t_lo, t_hi)`
- **In plain words:** Invert DIPPR form 106 for temperature by bracketed bisection.
- **Inputs:**

  - `c`: 5 finite caller coefficients in row order, in the caller's units.
  - `tc`: Critical temperature in K, finite and positive.
  - `y`: Property value in the caller coefficients' units, finite.
  - `t_lo`: Lower bracket temperature in K, finite and positive.
  - `t_hi`: Upper bracket temperature in K, finite and above t_lo.

- **Result:** Temperature in K.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. The finite positive temperature bounds must increase and bracket the requested property; critical-temperature forms require the upper bound at most the critical temperature. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_106_TEMPERATURE({0.5,0.3,0.0,0.0,0.0},600.0,0.3484226509679745,200.0,450.0)
  ```

  ```text
  420.000000000
  ```

### `CHEMPROPS.DIPPR_107_TEMPERATURE`

- **Call:** `=CHEMPROPS.DIPPR_107_TEMPERATURE(c, y, t_lo, t_hi)`
- **In plain words:** Invert DIPPR form 107 for temperature by bracketed bisection.
- **Inputs:**

  - `c`: 5 finite caller coefficients in row order, in the caller's units.
  - `y`: Property value in the caller coefficients' units, finite.
  - `t_lo`: Lower bracket temperature in K, finite and positive.
  - `t_hi`: Upper bracket temperature in K, finite and above t_lo.

- **Result:** Temperature in K.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. The finite positive temperature bounds must increase and bracket the requested property; critical-temperature forms require the upper bound at most the critical temperature. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.DIPPR_107_TEMPERATURE({1.0,100.0,500.0,0.0,300.0},64.64111160892033,200.0,450.0)
  ```

  ```text
  420.000000000
  ```

### `CHEMPROPS.KAY_TC`

- **Call:** `=CHEMPROPS.KAY_TC(x, tc)`
- **In plain words:** Combine mole-fraction-weighted critical temperature in K with Kay's rule.
- **Inputs:**

  - `x`: Mole fractions in one row or column, finite, nonnegative, summing to 1.
  - `tc`: Pure-component values, same count and order as x, in K.

- **Result:** A number in the input property units.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. Kay fractions must be finite, nonnegative and sum to one; component values must have the same count. Diameters must be positive; well depths must be nonnegative and the interaction parameter below one. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.KAY_TC({0.125,0.375,0.25,0.25},{400.0,520.0,610.0,330.0})
  ```

  ```text
  480.000000000
  ```

### `CHEMPROPS.KAY_PC`

- **Call:** `=CHEMPROPS.KAY_PC(x, pc)`
- **In plain words:** Combine mole-fraction-weighted critical pressure in Pa with Kay's rule.
- **Inputs:**

  - `x`: Mole fractions in one row or column, finite, nonnegative, summing to 1.
  - `pc`: Pure-component values, same count and order as x, in Pa.

- **Result:** A number in the input property units.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. Kay fractions must be finite, nonnegative and sum to one; component values must have the same count. Diameters must be positive; well depths must be nonnegative and the interaction parameter below one. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.KAY_PC({0.125,0.375,0.25,0.25},{4000000.0,3100000.0,5500000.0,2200000.0})
  ```

  ```text
  3587500.00000
  ```

### `CHEMPROPS.KAY_OMEGA`

- **Call:** `=CHEMPROPS.KAY_OMEGA(x, omega)`
- **In plain words:** Combine mole-fraction-weighted unitless acentric factor with Kay's rule.
- **Inputs:**

  - `x`: Mole fractions in one row or column, finite, nonnegative, summing to 1.
  - `omega`: Pure-component values, same count and order as x, in unitless.

- **Result:** A number in the input property units.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. Kay fractions must be finite, nonnegative and sum to one; component values must have the same count. Diameters must be positive; well depths must be nonnegative and the interaction parameter below one. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.KAY_OMEGA({0.125,0.375,0.25,0.25},{0.1,0.3,-0.05,0.22})
  ```

  ```text
  0.167500000000
  ```

### `CHEMPROPS.LORENTZ_SIGMA`

- **Call:** `=CHEMPROPS.LORENTZ_SIGMA(sigma_i, sigma_j)`
- **In plain words:** Combine two Lennard-Jones diameters with the Lorentz rule.
- **Inputs:**

  - `sigma_i`: Diameter of component i, finite and positive, in caller units.
  - `sigma_j`: Diameter of component j, finite and positive, in the same units.

- **Result:** A number in the input property units.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. Kay fractions must be finite, nonnegative and sum to one; component values must have the same count. Diameters must be positive; well depths must be nonnegative and the interaction parameter below one. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.LORENTZ_SIGMA(1e-10,3e-10)
  ```

  ```text
  2.00000000000e-10
  ```

### `CHEMPROPS.BERTHELOT_EPSILON`

- **Call:** `=CHEMPROPS.BERTHELOT_EPSILON(eps_i, eps_j, k_ij)`
- **In plain words:** Combine two Lennard-Jones well depths with the Berthelot rule.
- **Inputs:**

  - `eps_i`: Well depth of component i, finite and nonnegative, in caller units.
  - `eps_j`: Well depth of component j, finite and nonnegative, in the same units.
  - `k_ij`: Unitless binary interaction parameter, finite and below 1.

- **Result:** A number in the input property units.
- **Errors:** `#NUM!` reports invalid inputs or an unrepresentable result. Kay fractions must be finite, nonnegative and sum to one; component values must have the same count. Diameters must be positive; well depths must be nonnegative and the interaction parameter below one. A wrong range length gives `#VALUE!`. Correct the input named in the error.
- **Example:**

  ```excel
  =CHEMPROPS.BERTHELOT_EPSILON(0.0,5.0,0.2)
  ```

  ```text
  0.00000000000
  ```

## Errors

| Failure | Excel cell |
|---|---|
| Core invalid input, including out-of-range arguments | `#NUM!` |
| Core no value, including an unrepresentable result | `#NUM!` |
| Wrapper bad call, including a wrong coefficient count | `#VALUE!` |
| Other translated wrapper failures | `#VALUE!` |

The runtime passes the wrapper message to `CustomFunctions.Error`. Hover over an error
cell for the input field and reason, when available. For example, `CG_TC(0)` reports
`invalid_input: sum: must be finite and greater than 0`. A wrong array length reports
`bad_call` without a field. No current wrapper failure maps to the supported `#N/A`
factory code. Errors outside `ChemPropsError` propagate unchanged.

## Number types

Excel gives and takes 64-bit floating-point numbers (double precision). This add-in has no single-precision version.
Results are numbers, except `IS_INCHIKEY` (TRUE or FALSE) and `PARSE_RECORD` (a row of 13 cells that spills to the right).
The units of a result are the units that each function section gives. Functions that take caller coefficients give results in the units of those coefficients.

## Accuracy

The tests give the same inputs to the add-in and to the native Rust code, and compare the two results.
They use invented test inputs, not measured data. The largest difference found is 0: every result is the same 64-bit number.
The tests check that the equations are evaluated as written. They do not check how close a correlation is to a real chemical.

## Standard deviations

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows this call in each language.

Existing formulas do not change. This section is for a sheet where a measured input has a standard deviation. Each function in the table has a twin with `_U` at the end.

The same name cannot return the standard deviation, because one cell holds one number. The `_U` twin takes the inputs, then one standard deviation for each input, and returns a row of three cells.

Plain formula and `_U` formula side by side:

```text
=CHEMPROPS.CG_TC(1.5)
=CHEMPROPS.CG_TC_U(1.5, 0.1)
```

The first formula gives one number, about 73.4410841014. The second gives the same value in its first cell, the standard deviation (about 12.0752) in its second cell and an empty note in its third cell. With a standard deviation of 0.8 the note cell holds `near_limit: ... input sum ...` and the result stays whole.

Inputs are independent. A call with linked inputs needs the `propagate` function of the [JavaScript module](wasm.md) with a correlation matrix.

| Excel name | Arguments (the standard deviations follow with the suffix `_sd`) | In plain words |
| --- | --- | --- |
| `CHEMPROPS.CG_TC_U` | sum, sum_sd | The same calculation as [`cg_tc`](#cg_tc), for numbers that come with an uncertainty. |
| `CHEMPROPS.CG_PC_U` | sum, sum_sd | The same calculation as [`cg_pc`](#cg_pc), for numbers that come with an uncertainty. |
| `CHEMPROPS.CG_VC_U` | sum, sum_sd | The same calculation as [`cg_vc`](#cg_vc), for numbers that come with an uncertainty. |
| `CHEMPROPS.CG_TB_U` | sum, sum_sd | The same calculation as [`cg_tb`](#cg_tb), for numbers that come with an uncertainty. |
| `CHEMPROPS.CG_TM_U` | sum, sum_sd | The same calculation as [`cg_tm`](#cg_tm), for numbers that come with an uncertainty. |
| `CHEMPROPS.CG_OMEGA_U` | sum, sum_sd | The same calculation as [`cg_omega`](#cg_omega), for numbers that come with an uncertainty. |
| `CHEMPROPS.RACKETT_VOLUME_U` | tc, pc, zra, t, tc_sd, pc_sd, zra_sd, t_sd | The same calculation as [`rackett_volume`](#rackett_volume), for numbers that come with an uncertainty. |
| `CHEMPROPS.RACKETT_VOLUME_REF_U` | tc, zra, t_ref, v_ref, t, tc_sd, zra_sd, t_ref_sd, v_ref_sd, t_sd | The same calculation as [`rackett_volume_ref`](#rackett_volume_ref), for numbers that come with an uncertainty. |
| `CHEMPROPS.COSTALD_VOLUME_U` | tc, v_star, omega, t, tc_sd, v_star_sd, omega_sd, t_sd | The same calculation as [`costald_volume`](#costald_volume), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_TB_U` | sum, sum_sd | The same calculation as [`joback_tb`](#joback_tb), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_TM_U` | sum, sum_sd | The same calculation as [`joback_tm`](#joback_tm), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_TC_U` | tb, sum, tb_sd, sum_sd | The same calculation as [`joback_tc`](#joback_tc), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_PC_U` | atoms, sum, atoms_sd, sum_sd | The same calculation as [`joback_pc`](#joback_pc), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_VC_U` | sum, sum_sd | The same calculation as [`joback_vc`](#joback_vc), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_HF_U` | sum, sum_sd | The same calculation as [`joback_hf`](#joback_hf), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_GF_U` | sum, sum_sd | The same calculation as [`joback_gf`](#joback_gf), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_HVAP_U` | sum, sum_sd | The same calculation as [`joback_hvap`](#joback_hvap), for numbers that come with an uncertainty. |
| `CHEMPROPS.JOBACK_HFUS_U` | sum, sum_sd | The same calculation as [`joback_hfus`](#joback_hfus), for numbers that come with an uncertainty. |
| `CHEMPROPS.LYDERSEN_TC_U` | tb, sum, tb_sd, sum_sd | The same calculation as [`lydersen_tc`](#lydersen_tc), for numbers that come with an uncertainty. |
| `CHEMPROPS.LYDERSEN_PC_U` | mw, sum, mw_sd, sum_sd | The same calculation as [`lydersen_pc`](#lydersen_pc), for numbers that come with an uncertainty. |
| `CHEMPROPS.LYDERSEN_VC_U` | sum, sum_sd | The same calculation as [`lydersen_vc`](#lydersen_vc), for numbers that come with an uncertainty. |
| `CHEMPROPS.LETSOU_STIEL_VISCOSITY_U` | tc, pc, omega, mw, t, tc_sd, pc_sd, omega_sd, mw_sd, t_sd | The same calculation as [`letsou_stiel_viscosity`](#letsou_stiel_viscosity), for numbers that come with an uncertainty. |
| `CHEMPROPS.CHAPMAN_ENSKOG_VISCOSITY_U` | mw, sigma, eps_k, t, mw_sd, sigma_sd, eps_k_sd, t_sd | The same calculation as [`chapman_enskog_viscosity`](#chapman_enskog_viscosity), for numbers that come with an uncertainty. |
| `CHEMPROPS.SATO_RIEDEL_CONDUCTIVITY_U` | tc, tb, mw, t, tc_sd, tb_sd, mw_sd, t_sd | The same calculation as [`sato_riedel_conductivity`](#sato_riedel_conductivity), for numbers that come with an uncertainty. |
| `CHEMPROPS.EUCKEN_CONDUCTIVITY_U` | mw, cv, eta, mw_sd, cv_sd, eta_sd | The same calculation as [`eucken_conductivity`](#eucken_conductivity), for numbers that come with an uncertainty. |
| `CHEMPROPS.EUCKEN_MODIFIED_CONDUCTIVITY_U` | mw, cv, eta, mw_sd, cv_sd, eta_sd | The same calculation as [`eucken_modified_conductivity`](#eucken_modified_conductivity), for numbers that come with an uncertainty. |
| `CHEMPROPS.ANTOINE_PRESSURE_U` | a, b, c, t, a_sd, b_sd, c_sd, t_sd | The same calculation as [`antoine_pressure`](#antoine_pressure), for numbers that come with an uncertainty. |
| `CHEMPROPS.ANTOINE_TEMPERATURE_U` | a, b, c, p, a_sd, b_sd, c_sd, p_sd | The same calculation as [`antoine_temperature`](#antoine_temperature), for numbers that come with an uncertainty. |
| `CHEMPROPS.LEE_KESLER_PRESSURE_U` | tc, pc, omega, t, tc_sd, pc_sd, omega_sd, t_sd | The same calculation as [`lee_kesler_pressure`](#lee_kesler_pressure), for numbers that come with an uncertainty. |
| `CHEMPROPS.AMBROSE_WALTON_PRESSURE_U` | tc, pc, omega, t, tc_sd, pc_sd, omega_sd, t_sd | The same calculation as [`ambrose_walton_pressure`](#ambrose_walton_pressure), for numbers that come with an uncertainty. |
| `CHEMPROPS.ACENTRIC_FACTOR_U` | pc, psat, pc_sd, psat_sd | The same calculation as [`acentric_factor`](#acentric_factor), for numbers that come with an uncertainty. |
| `CHEMPROPS.LEE_KESLER_ACENTRIC_U` | tc, pc, tb, tc_sd, pc_sd, tb_sd | The same calculation as [`lee_kesler_acentric`](#lee_kesler_acentric), for numbers that come with an uncertainty. |
| `CHEMPROPS.WATSON_ENTHALPY_U` | tc, t_ref, h_ref, n, t, tc_sd, t_ref_sd, h_ref_sd, n_sd, t_sd | The same calculation as [`watson_enthalpy`](#watson_enthalpy), for numbers that come with an uncertainty. |
| `CHEMPROPS.PITZER_ENTHALPY_U` | tc, omega, t, tc_sd, omega_sd, t_sd | The same calculation as [`pitzer_enthalpy`](#pitzer_enthalpy), for numbers that come with an uncertainty. |
| `CHEMPROPS.RIEDEL_ENTHALPY_U` | tc, pc, tb, tc_sd, pc_sd, tb_sd | The same calculation as [`riedel_enthalpy`](#riedel_enthalpy), for numbers that come with an uncertainty. |
| `CHEMPROPS.CHEN_ENTHALPY_U` | tc, pc, tb, tc_sd, pc_sd, tb_sd | The same calculation as [`chen_enthalpy`](#chen_enthalpy), for numbers that come with an uncertainty. |
| `CHEMPROPS.RECORD_EVAL_U` | record, t, t_sd | The same calculation as [`record_eval`](#record_eval), for a temperature that comes with an uncertainty. |
| `CHEMPROPS.LORENTZ_SIGMA_U` | sigma_i, sigma_j, sigma_i_sd, sigma_j_sd |
| `CHEMPROPS.BERTHELOT_EPSILON_U` | eps_i, eps_j, k_ij, eps_i_sd, eps_j_sd, k_ij_sd |

Rules of the `_U` functions:

- The arguments are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. A standard deviation has the unit of its input; for a temperature it is a difference in K.
- The result is a row of three cells: value, std_dev, note. The value has the same bits as the plain result. When all standard deviations are 0, std_dev is 0.
- An empty standard deviation cell counts as 0.
- The note cell is empty. When the interval of 2 standard deviations around an input leaves the valid range of that input, the result is still complete and the note cell holds a `near_limit` text that names the input.
- When an output is unavailable, its first two cells show `#N/A` and the note cell gives the reason. Every function here has one output, so an unavailable output gives the error instead.
- A standard deviation that is negative, infinite or not a number gives an error that names `std_dev`. A nominal value outside its range gives the same error as the plain function.

Functions that Excel does not have today are not in scope for `_U`: the functions with arrays of coefficients or counts (`DIPPR_100` to `DIPPR_107`, their `_TEMPERATURE` forms, `WAGNER_PRESSURE`, `WAGNER36_PRESSURE`, `GROUP_SUM`, `JOBACK_CP`, `JOBACK_VISCOSITY`, `NASA7_*`, `NASA9_*`, `SHOMATE_*`, `KAY_*`), `PARSE_RECORD` and `IS_INCHIKEY`. The `_propagate` calls with a correlation matrix, the single-precision forms and the batch functions of the Rust crate also have no Excel function.

## Release notes

This list shows what a user of the Excel add-in can see, newest first. The Excel add-in is not in a registry and has no release number of its own.

- 2026-12-14: this page now has a section for every function, with an example that a test runs.
- The functions are the same as in the Rust crate `ricemath-chem-props` 0.1.1 (2026-12-08).

The full list for all languages is in [CHANGELOG.md](https://github.com/ricemath/ricemath-chem-props/blob/main/CHANGELOG.md).

## Help

If something does not work, open an issue: [https://github.com/ricemath/ricemath-chem-props/issues](https://github.com/ricemath/ricemath-chem-props/issues).

Not in this language: record_eval_propagate, eucken_conductivity_propagate, eucken_modified_conductivity_propagate, antoine_pressure_propagate, antoine_temperature_propagate, acentric_factor_propagate, ambrose_walton_pressure_propagate, lee_kesler_acentric_propagate, lee_kesler_pressure_propagate, chen_enthalpy_propagate, pitzer_enthalpy_propagate, riedel_enthalpy_propagate, watson_enthalpy_propagate, joback_vc_propagate, joback_hf_propagate, joback_gf_propagate, joback_hvap_propagate, joback_hfus_propagate, lydersen_tc_propagate, lydersen_pc_propagate, lydersen_vc_propagate, lorentz_sigma_propagate, berthelot_epsilon_propagate, letsou_stiel_viscosity_propagate, chapman_enskog_viscosity_propagate, sato_riedel_conductivity_propagate, cg_tc_propagate, cg_pc_propagate, cg_vc_propagate, cg_tb_propagate, cg_tm_propagate, cg_omega_propagate, rackett_volume_propagate, rackett_volume_ref_propagate, costald_volume_propagate, joback_tb_propagate, joback_tm_propagate, joback_tc_propagate, joback_pc_propagate, batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch (the batch functions of the Rust crate)..

## Technical notes

These notes are for people who work on the add-in.

### How it works

The manifest's shared runtime page, `excel/src/functions.html`, loads Office.js and
compiled `register.js`. On `Office.onReady`, the runtime fetches wasm beside
`register.js`, initializes the engine, installs the Office error factory, and
associates every id with its function.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from JSDoc in
`excel/src/functions.ts`: names, parameter descriptions and shapes. The registration
map supplies implementations. TypeScript adapts worksheet ranges to the JavaScript
wrapper, which calls Rust wasm through the C boundary to the core correlations.
See [the wasm document](wasm.md) for ABI and engine rules. Do not overlap calls on one instance.

### Lint and tests

The test of this page runs each formula block and compares the cell value (12 significant digits) with the text block after it.

Run `nice -n 10 tools/gate.sh` from the repository root. Its last line must be
`GATE GREEN`. The Excel steps check generated metadata, strict TypeScript types,
ESLint with typescript-eslint strict rules, Prettier, exception syntax, the
manifest, Node custom-function tests over wasm, and the add-in build. Optional
missing tools print SKIPPED. The gate does not run npm install or sideload Excel.

The owner installs the host tools separately:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The default prefix is `~/.local/share/ricemath-js-tools`; `RICEMATH_JS_TOOLS`
can override it. Put its `node_modules/.bin` on PATH for manual tool commands.
Lint exceptions use only `// eslint-disable-next-line <rule> -- <reason>`.
No runtime npm dependency is required by the add-in sources.

Tests use `node:test`, need no Excel host, and run on Node 22 or later with type
stripping. The gate builds wasm and native fixture results, sets
`RICEMATH_CHEM_PROPS_WASM` and `RICEMATH_CHEM_PROPS_RESULTS`, then runs:

```sh
node --experimental-strip-types --test excel/tests/*.test.ts
```

Tests cover registration, metadata, manifest errors, build resources, error mapping,
worksheet shapes, and fixture replay against native results. `excel/tests/docs.test.ts`
checks every function id, example output with numbered line failures, and the source
block against the example file. Run it after building wasm:

```sh
RICEMATH_CHEM_PROPS_WASM="$PWD/target/wasm/ricemath_chem_props_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

### Example program

These invented inputs describe no measured property data. The program calls Excel's
functions without Office.js: five formulas from different modules at 12 significant
digits, followed by two error cells with hover messages.

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_chem_props_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value (12 significant digits) or error: hover message
=CHEMPROPS.ANTOINE_PRESSURE(8,1500,-40,300) | 170.125427985
=CHEMPROPS.JOBACK_TB(100) | 298.000000000
=CHEMPROPS.RACKETT_VOLUME(500,5000000,0.25,300) | 0.0000715135765812
=CHEMPROPS.DIPPR_100({1,2,3,4,5},2) | 129.000000000
=CHEMPROPS.PITZER_ENTHALPY(500,0.2,300) | 27274.7368849
=CHEMPROPS.CG_TC(0) | #NUM!: invalid_input: sum: must be finite and greater than 0
=CHEMPROPS.DIPPR_100({1,2},300) | #VALUE!: bad_call
```

The source of `excel/examples/example.ts`:

```ts
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import path from "node:path";
import { load } from "../../wasm/js/chem-props.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

/** Print formula results using invented caller inputs, without an Excel host. */
export async function runExample(modulePath: string): Promise<string> {
  setEngine(await load(await readFile(modulePath)));
  const rows: [string, () => number][] = [
    [
      "=CHEMPROPS.ANTOINE_PRESSURE(8,1500,-40,300)",
      (): number => functions.antoine_pressure(8, 1500, -40, 300),
    ],
    ["=CHEMPROPS.JOBACK_TB(100)", (): number => functions.joback_tb(100)],
    [
      "=CHEMPROPS.RACKETT_VOLUME(500,5000000,0.25,300)",
      (): number => functions.rackett_volume(500, 5000000, 0.25, 300),
    ],
    [
      "=CHEMPROPS.DIPPR_100({1,2,3,4,5},2)",
      (): number => functions.dippr_100([[1, 2, 3, 4, 5]], 2),
    ],
    [
      "=CHEMPROPS.PITZER_ENTHALPY(500,0.2,300)",
      (): number => functions.pitzer_enthalpy(500, 0.2, 300),
    ],
    ["=CHEMPROPS.CG_TC(0)", (): number => functions.cg_tc(0)],
    ["=CHEMPROPS.DIPPR_100({1,2},300)", (): number => functions.dippr_100([[1, 2]], 300)],
  ];
  return (
    "Formula | Cell value (12 significant digits) or error: hover message\n" +
    rows
      .map(([formula, evaluate]): string => {
        try {
          return `${formula} | ${evaluate().toPrecision(12)}`;
        } catch (error: unknown) {
          if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
          return `${formula} | ${error.message}`;
        }
      })
      .join("\n") +
    "\n"
  );
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const modulePath = process.argv[2];
  if (!modulePath) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  process.stdout.write(await runExample(modulePath));
}
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
