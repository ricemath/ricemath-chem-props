# Excel add-in

## Status

The Office.js add-in is implemented and unpublished. Nothing has been published to
AppSource or npm. The XLL chain follows; it is not part of this Office.js add-in.
The manifest URLs are placeholders for local sideloading, not a hosted service.

## Functions

Every Excel name uses the namespace `CHEMPROPS`, for example
`=CHEMPROPS.JOBACK_TB(100)`. Only double precision is exposed: the functions call
the wasm wrapper's `f64` members. There is no Excel f32 variant.

The table lists arguments in call order, their units and accepted ranges, the
result, and the Rust function. All coefficients and contribution sums come from
the caller; no property database is included. Finite means neither NaN nor infinity.
Matrix arguments accept worksheet ranges and are flattened in row order; the
stated number of entries must match exactly. Commas in the examples assume an
English Excel formula locale; other locales may use different separators.

| Excel name (id after the dot) | Arguments: units and ranges | Result | Rust function |
|---|---|---|---|
| `CHEMPROPS.IS_INCHIKEY` | `key`: Unitless text: 14 uppercase letters, a hyphen, 10 uppercase letters, a hyphen, one uppercase letter. | Unitless TRUE if the key has the required form, otherwise FALSE. | `is_inchikey` |
| `CHEMPROPS.CG_TC` | `sum`: Unitless contribution sum, finite and greater than zero. | Critical temperature in K; negative or nonfinite results are errors. | `cg_tc` |
| `CHEMPROPS.CG_PC` | `sum`: Unitless contribution sum, finite. | Critical pressure in Pa. | `cg_pc` |
| `CHEMPROPS.CG_VC` | `sum`: Contribution sum in the method's units, finite. | Critical volume in m^3/mol; negative or nonfinite results are errors. | `cg_vc` |
| `CHEMPROPS.CG_TB` | `sum`: Unitless contribution sum, finite and greater than zero. | K. | `cg_tb` |
| `CHEMPROPS.CG_TM` | `sum`: Unitless contribution sum, finite and greater than zero. | K. | `cg_tm` |
| `CHEMPROPS.CG_OMEGA` | `sum`: Unitless contribution sum, finite and greater than zero. | Unitless acentric factor. | `cg_omega` |
| `CHEMPROPS.RACKETT_VOLUME` | `tc`: Critical temperature in K, finite and greater than zero.; `pc`: Critical pressure in Pa, finite and greater than zero.; `zra`: Unitless Rackett factor, finite and greater than zero.; `t`: Temperature in K, finite, positive and at most tc. | Molar volume in m^3/mol. | `rackett_volume` |
| `CHEMPROPS.RACKETT_VOLUME_REF` | `tc`: Critical temperature in K, finite and greater than zero.; `zra`: Unitless Rackett factor, finite and greater than zero.; `t_ref`: Reference temperature in K, finite, positive and at most tc.; `v_ref`: Reference volume in m^3/mol, finite and greater than zero.; `t`: Temperature in K, finite, positive and at most tc. | Molar volume in m^3/mol. | `rackett_volume_ref` |
| `CHEMPROPS.COSTALD_VOLUME` | `tc`: Critical temperature in K, finite and greater than zero.; `v_star`: Characteristic volume in m^3/mol, finite and greater than zero.; `omega`: Unitless acentric factor, finite.; `t`: Temperature in K, finite and positive; 0.25 <= t/tc <= 0.95. | Molar volume in m^3/mol. | `costald_volume` |
| `CHEMPROPS.DIPPR_100` | `c`: Caller coefficients in caller units, 5 finite entries in row order.; `t`: Temperature in K, finite and positive. | Property in the caller coefficients' units. | `dippr_100` |
| `CHEMPROPS.DIPPR_101` | `c`: Caller coefficients in caller units, 5 finite entries in row order.; `t`: Temperature in K, finite and positive. | Property in the caller coefficients' units. | `dippr_101` |
| `CHEMPROPS.DIPPR_102` | `c`: Caller coefficients in caller units, 4 finite entries in row order.; `t`: Temperature in K, finite and positive. | Property in the caller coefficients' units. | `dippr_102` |
| `CHEMPROPS.DIPPR_104` | `c`: Caller coefficients in caller units, 5 finite entries in row order.; `t`: Temperature in K, finite and positive. | Property in the caller coefficients' units. | `dippr_104` |
| `CHEMPROPS.DIPPR_105` | `c`: Caller coefficients in caller units, 4 finite entries in row order. B and C must be positive.; `t`: Temperature in K, finite and positive; at most C. | Property in the caller coefficients' units. | `dippr_105` |
| `CHEMPROPS.DIPPR_106` | `c`: Caller coefficients in caller units, 5 finite entries in row order.; `tc`: Critical temperature in K, finite and greater than zero.; `t`: Temperature in K, finite and positive; at most tc. | Property in the caller coefficients' units. | `dippr_106` |
| `CHEMPROPS.DIPPR_107` | `c`: Caller coefficients in caller units, 5 finite entries in row order. C and E must be positive.; `t`: Temperature in K, finite and positive. | Property in the caller coefficients' units. | `dippr_107` |
| `CHEMPROPS.GROUP_SUM` | `counts`: Unitless finite nonnegative counts; fractions and empty ranges allowed.; `values`: Finite contributions in method units, same flattened length as counts. | Sum in the contribution units. | `group_sum` |
| `CHEMPROPS.JOBACK_TB` | `sum`: Contribution sum in the method's units, finite. | K. | `joback_tb` |
| `CHEMPROPS.JOBACK_TM` | `sum`: Contribution sum in the method's units, finite. | K. | `joback_tm` |
| `CHEMPROPS.JOBACK_TC` | `tb`: Boiling temperature in K, finite and greater than zero.; `sum`: Contribution sum in the method's units, finite. | K. | `joback_tc` |
| `CHEMPROPS.JOBACK_PC` | `atoms`: Unitless atom count, finite and greater than zero.; `sum`: Contribution sum in the method's units, finite. | Pa. | `joback_pc` |
| `CHEMPROPS.JOBACK_VC` | `sum`: Contribution sum in the method's units, finite. | m^3/mol. | `joback_vc` |
| `CHEMPROPS.JOBACK_HF` | `sum`: Contribution sum in the method's units, finite. | J/mol. | `joback_hf` |
| `CHEMPROPS.JOBACK_GF` | `sum`: Contribution sum in the method's units, finite. | J/mol. | `joback_gf` |
| `CHEMPROPS.JOBACK_HVAP` | `sum`: Contribution sum in the method's units, finite. | J/mol. | `joback_hvap` |
| `CHEMPROPS.JOBACK_HFUS` | `sum`: Contribution sum in the method's units, finite. | J/mol. | `joback_hfus` |
| `CHEMPROPS.JOBACK_CP` | `sums`: Four finite contribution sums in the method's units, in row order.; `t`: Temperature in K, finite and greater than zero. | J/(mol K). | `joback_cp` |
| `CHEMPROPS.JOBACK_VISCOSITY` | `mw`: Molar mass in g/mol, finite and greater than zero.; `sums`: Two finite contribution sums in the method's units, in row order.; `t`: Temperature in K, finite and greater than zero. | Pa s. | `joback_viscosity` |
| `CHEMPROPS.LYDERSEN_TC` | `tb`: Boiling temperature in K, finite and greater than zero.; `sum`: Contribution sum in the method's units, finite. | K. | `lydersen_tc` |
| `CHEMPROPS.LYDERSEN_PC` | `mw`: Molar mass in g/mol, finite and greater than zero.; `sum`: Contribution sum in the method's units, finite. | Pa. | `lydersen_pc` |
| `CHEMPROPS.LYDERSEN_VC` | `sum`: Contribution sum in the method's units, finite. | m^3/mol. | `lydersen_vc` |
| `CHEMPROPS.NASA7_CP_R` | `a`: 7 finite caller coefficients in row order; caller selects temperature range.; `t`: Temperature in K, finite and positive. | Unitless. | `nasa7_cp_r` |
| `CHEMPROPS.NASA7_H_RT` | `a`: 7 finite caller coefficients in row order; caller selects temperature range.; `t`: Temperature in K, finite and positive. | Unitless. | `nasa7_h_rt` |
| `CHEMPROPS.NASA7_S_R` | `a`: 7 finite caller coefficients in row order; caller selects temperature range.; `t`: Temperature in K, finite and positive. | Unitless. | `nasa7_s_r` |
| `CHEMPROPS.NASA9_CP_R` | `a`: 9 finite caller coefficients in row order; caller selects temperature range.; `t`: Temperature in K, finite and positive. | Unitless. | `nasa9_cp_r` |
| `CHEMPROPS.NASA9_H_RT` | `a`: 9 finite caller coefficients in row order; caller selects temperature range.; `t`: Temperature in K, finite and positive. | Unitless. | `nasa9_h_rt` |
| `CHEMPROPS.NASA9_S_R` | `a`: 9 finite caller coefficients in row order; caller selects temperature range.; `t`: Temperature in K, finite and positive. | Unitless. | `nasa9_s_r` |
| `CHEMPROPS.SHOMATE_CP` | `c`: 8 finite caller coefficients A, B, C, D, E, F, G, H in form units, row order.; `t`: Temperature in K, finite and positive. | J/(mol K). | `shomate_cp` |
| `CHEMPROPS.SHOMATE_ENTHALPY` | `c`: 8 finite caller coefficients A, B, C, D, E, F, G, H in form units, row order.; `t`: Temperature in K, finite and positive. | kJ/mol. | `shomate_enthalpy` |
| `CHEMPROPS.SHOMATE_ENTROPY` | `c`: 8 finite caller coefficients A, B, C, D, E, F, G, H in form units, row order.; `t`: Temperature in K, finite and positive. | J/(mol K). | `shomate_entropy` |
| `CHEMPROPS.LETSOU_STIEL_VISCOSITY` | `tc`: Critical temperature in K, finite and positive.; `pc`: Critical pressure in Pa, finite and positive.; `omega`: Unitless acentric factor, finite.; `mw`: Molar mass in g/mol, finite and positive.; `t`: Temperature in K, finite and positive. | Pa s. | `letsou_stiel_viscosity` |
| `CHEMPROPS.CHAPMAN_ENSKOG_VISCOSITY` | `mw`: Molar mass in g/mol, finite and positive.; `sigma`: Collision diameter in angstrom, finite and positive.; `eps_k`: Collision energy divided by k in K, finite and positive.; `t`: Temperature in K, finite and positive. | Pa s. | `chapman_enskog_viscosity` |
| `CHEMPROPS.SATO_RIEDEL_CONDUCTIVITY` | `tc`: Critical temperature in K, finite and positive.; `tb`: Boiling temperature in K, finite, positive and less than tc.; `mw`: Molar mass in g/mol, finite and positive.; `t`: Temperature in K, finite and positive. At most tc. | W/(m K). | `sato_riedel_conductivity` |
| `CHEMPROPS.EUCKEN_CONDUCTIVITY` | `mw`: Molar mass in g/mol, finite and positive.; `cv`: Heat capacity in J/(mol K), finite and positive.; `eta`: Viscosity in Pa s, finite and positive. | W/(m K). | `eucken_conductivity` |
| `CHEMPROPS.EUCKEN_MODIFIED_CONDUCTIVITY` | `mw`: Molar mass in g/mol, finite and positive.; `cv`: Heat capacity in J/(mol K), finite and positive.; `eta`: Viscosity in Pa s, finite and positive. | W/(m K). | `eucken_modified_conductivity` |
| `CHEMPROPS.ANTOINE_PRESSURE` | `a`: Base-10 fit coefficient, finite and unitless.; `b`: Base-10 fit coefficient in fit temperature units, finite; negative allowed.; `c`: Temperature offset in fit units, finite.; `t`: Temperature in fit units, finite; t + c > 0. | Pressure in fit units. | `antoine_pressure` |
| `CHEMPROPS.ANTOINE_TEMPERATURE` | `a`: Base-10 fit coefficient, finite and unitless.; `b`: Base-10 fit coefficient in fit temperature units, finite; negative allowed.; `c`: Temperature offset in fit units, finite.; `p`: Pressure in fit units, finite and positive; b/(a-log10(p)) > 0. | Temperature in fit units. | `antoine_temperature` |
| `CHEMPROPS.WAGNER_PRESSURE` | `coef`: 4 finite unitless caller coefficients A, B, C, D in row order.; `tc`: Critical temperature in K, finite and positive.; `pc`: Critical pressure in Pa, finite and positive.; `t`: Temperature in K, finite and positive. At most tc. | Pa. | `wagner_pressure` |
| `CHEMPROPS.WAGNER36_PRESSURE` | `coef`: 4 finite unitless caller coefficients A, B, C, D in row order.; `tc`: Critical temperature in K, finite and positive.; `pc`: Critical pressure in Pa, finite and positive.; `t`: Temperature in K, finite and positive. At most tc. | Pa. | `wagner36_pressure` |
| `CHEMPROPS.LEE_KESLER_PRESSURE` | `tc`: Critical temperature in K, finite and positive.; `pc`: Critical pressure in Pa, finite and positive.; `omega`: Unitless acentric factor, finite.; `t`: Temperature in K, finite and positive. At most tc. | Pa. | `lee_kesler_pressure` |
| `CHEMPROPS.AMBROSE_WALTON_PRESSURE` | `tc`: Critical temperature in K, finite and positive.; `pc`: Critical pressure in Pa, finite and positive.; `omega`: Unitless acentric factor, finite.; `t`: Temperature in K, finite and positive. At most tc. | Pa. | `ambrose_walton_pressure` |
| `CHEMPROPS.ACENTRIC_FACTOR` | `pc`: Critical pressure in Pa, finite and positive.; `psat`: Saturation pressure at 0.7 tc in Pa, finite and positive. | Unitless. | `acentric_factor` |
| `CHEMPROPS.LEE_KESLER_ACENTRIC` | `tc`: Critical temperature in K, finite and positive.; `pc`: Critical pressure in Pa, finite and positive.; `tb`: Boiling temperature at 101325 Pa in K, finite, positive and less than tc. | Unitless. | `lee_kesler_acentric` |
| `CHEMPROPS.WATSON_ENTHALPY` | `tc`: Critical temperature in K, finite and positive.; `t_ref`: Reference temperature in K, finite, positive and less than tc.; `h_ref`: Reference enthalpy in caller units, finite and positive.; `n`: Unitless exponent, finite and positive.; `t`: Temperature in K, finite and positive. At most tc. | Enthalpy in h_ref units. | `watson_enthalpy` |
| `CHEMPROPS.PITZER_ENTHALPY` | `tc`: Critical temperature in K, finite and positive.; `omega`: Unitless acentric factor, finite.; `t`: Temperature in K, finite and positive. At most tc. | J/mol. | `pitzer_enthalpy` |
| `CHEMPROPS.RIEDEL_ENTHALPY` | `tc`: Critical temperature in K, finite and positive.; `pc`: Critical pressure in Pa, finite and positive.; `tb`: Boiling temperature in K, finite, positive and less than tc. | J/mol. | `riedel_enthalpy` |
| `CHEMPROPS.CHEN_ENTHALPY` | `tc`: Critical temperature in K, finite and positive.; `pc`: Critical pressure in Pa, finite and positive.; `tb`: Boiling temperature in K, finite, positive and less than tc. | J/mol. | `chen_enthalpy` |
| `CHEMPROPS.PARSE_RECORD` | `line`: Text name;inchikey;cid;property;form;tmin;tmax;coefficients; positive K bounds with tmax > tmin, finite form coefficients. | One row: present, form (0 Antoine, 1 Wagner25, 2 Wagner36, 3-9 DIPPR100/101/102/104/105/106/107, 10 NASA7, 11 Shomate), count, tmin, tmax (K), c0..c7 (form units). | `parse_record` |
| `CHEMPROPS.RECORD_EVAL` | `record`: Numeric 13-cell row from PARSE_RECORD; present = 1, form integer 0-11, count integer 0-8, positive K bounds, finite coefficients in form units.; `t`: Temperature in K, finite, positive and within inclusive record bounds. | Property in the record form's units. | `record_eval` |

`IS_INCHIKEY` maps to `compound::is_inchikey`; the other Rust functions are in
the modules listed in [PLAN.md](../PLAN.md). The group methods take caller sums,
which `GROUP_SUM` can calculate from caller counts and contributions.

`PARSE_RECORD` spills a 13-cell row: present, form, count, tmin, tmax, c0 through
c7. A blank or comment line produces an absent record. Pass the complete row to
`RECORD_EVAL`; it requires present = 1. Record bounds use K, and result units
follow the selected form. NASA coefficients require the caller to choose the
appropriate temperature interval; the add-in does not select one.

## Errors

| Failure | Excel cell |
|---|---|
| Core invalid input, including out-of-range arguments | `#NUM!` |
| Core no value, including an unrepresentable result | `#NUM!` |
| Wrapper bad call, including a wrong coefficient count | `#VALUE!` |
| Other translated wrapper failures | `#VALUE!` |

The runtime passes the wrapper message to `CustomFunctions.Error`. Hover over
an error cell to see the message, including the input field and reason when
available. For example, `CG_TC(0)` reports
`invalid_input: sum: must be finite and greater than 0`.
A wrong array length reports `bad_call` without an input field.
The runtime supports the `#N/A` error factory code, but no current wrapper
failure maps to it. Errors outside `ChemPropsError` propagate unchanged.

## How it works

The manifest selects `excel/src/functions.html` as the shared runtime page.
That page loads Office.js and the compiled `register.js`. On `Office.onReady`,
the runtime fetches the wasm file beside `register.js`, initializes the engine,
installs the Office error factory, and associates every id with its function.

`excel/tools/addin.mjs` generates `excel/generated/functions.json` from the
JSDoc in `excel/src/functions.ts`. The metadata supplies Excel's names, parameter
descriptions and shapes; the registration map supplies the implementations.
The TypeScript functions adapt worksheet ranges to the JavaScript wrapper.
The wrapper calls the Rust wasm crate, which uses the C boundary and the core
Rust correlations. See [the wasm document](wasm.md) for the ABI and engine rules.
Do not overlap calls on one wasm instance.

## Build and sideload

These are **owner steps**, not gate operations. Sideloading requires an Excel
host with custom functions and shared runtime support, plus a trusted local
HTTPS server and certificate. No server or certificate is installed by the gate.

1. Install the Rust target once with `rustup target add wasm32-unknown-unknown`.
2. Build the wasm module from the repository root and copy it to the location
   expected by the add-in builder:

   ```sh
   cargo build --offline --locked --release -j 2 --target wasm32-unknown-unknown -p ricemath-chem-props-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_chem_props_wasm.wasm target/wasm/ricemath_chem_props_wasm.wasm
   ```

3. Put the host JavaScript tools on PATH (installation is below), then build:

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
   and the owner's add-in policy. Try `=CHEMPROPS.JOBACK_TB(100)`.

The offline gate's manifest check is local and structural. Online validation
with `office-addin-manifest validate target/excel/dist/manifest.xml` is an
additional owner check, using an owner-installed validator; the gate does not
install it or run it. Sideloading and host behavior require owner verification.

## Lint and tests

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

The tests cover function registration, generated metadata, manifest errors,
build resources, error mapping, worksheet shapes, and fixture replay against
native results. `excel/tests/docs.test.ts` checks every function id is documented,
compares example output line by line, detects a changed line with its number,
and checks that the source block below equals the example file. To run only
that test after building the wasm module:

```sh
RICEMATH_CHEM_PROPS_WASM="$PWD/target/wasm/ricemath_chem_props_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

## Example

All inputs below are invented examples, not measured property data. The program
prints five formulas from different modules, with numeric values at 12 significant
digits, followed by two error cells and their hover messages. It uses the same
functions as Excel without loading Office.js.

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
