# Release notes

- Pages for Kotlin, PHP, Swift and Visual Basic (package in preparation), their Languages lines, and gate steps that run `gate.sh` of each folder when it exists.
- Release CI: every test file of `capi/tests/` runs in the native and Alpine jobs (`cargo test --release --locked -p ricemath-chem-props-capi`) and in the emulated jobs under cross, except `c99_uncertain`, which runs natively and in Alpine. A check in `tests/capi_test_jobs.rs` fails when a test file is in no job and not in the exceptions list. The C99 test finds the built library under `CARGO_TARGET_DIR`.
- Release CI: the platform jobs copy the number crate into the one unpacked crate folder found by a glob (no folder with a star in its name), and stop with a message when there is not exactly one.
- Gate: the Ada gnatcheck step finds the tool in `$HOME/.local/opt/gnatcheck/gate-bin`, the rule file uses `Metrics_Cyclomatic_Complexity:20`, a missing AUnit with gprbuild is an error, and `Read_Number` in the Ada loader is split to complexity 20.
- Make `cargo test` pass with only Rust installed: a test that needs another program prints a SKIP line and returns, and fails in the gate (`RICEMATH_REPO_TESTS=1`).
- Add user pages for Fortran and COBOL, and run the tests of `fortran/` and `cobol/` in the gate.
- Expose the 14 inverse-temperature and mixture rules across the C, Java, wasm, Python, Perl, MATLAB, R, Fortran, COBOL, Office.js and XLL bindings.

- Add C, Java, WebAssembly and MATLAB/Octave bindings for the nine inverse functions and five simple mixture rules.
This file lists what is new for a user in each release of `ricemath-chem-props`.

## Unreleased
<!-- parts -->
- C#: `csharp/pack.sh` builds and tests the NuGet package RiceMath.ChemProps; `nuget.yml` uploads the artifact `nuget-package` and publishes nothing.

- The C shared library now names itself by its file name (`libricemath_chem_props_capi.so`, or `@rpath/...dylib` on macOS), so a program that links with it starts on another computer without the build folder.

- Release CI: the native, Alpine and emulated jobs package and test the crate with the local copy of `ricemath-core` (`vendor/generated/num-core`), because `ricemath-core` 0.1.3 is not on crates.io yet. This goes away when it is.

- Python source package: the shared number crate `ricemath-core` is a path dependency of the pyo3 module, so maturin packs it and pip can build the source package with no copy step.

- Rust API change (for release 0.2.0): `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` of `uncertain` are the shared types of `ricemath-core`, re-exported at the same paths, and `Fraction` is re-exported. `Measured::new` gives the shared `num_core::measured::UncertainError`, which converts into `UncertainError` with `?`. `WarningKind` has one more variant, `OutsideCalibration`. Results, warnings and error texts are the same.

- Test the package as a user gets it: the gate and `release-ci.yml` unpack the `.crate` file and run `cargo test` there; tests of the repository itself (documents, lint, generators, bindings) are left out of the package.
- CI: the GitHub gate runs for pushes to `main`, `dev-*` and `release/**` and for tags, and for pull requests; pushes to `task/...` branches no longer start a run.

- New in C#: a `Measured(Value, StdDev)` type and an overload with the same name for each of 39 in-scope functions, for example `ChemProps.CgTc(new Measured(1.5, 0.1))`. The result `Propagated` has `Value`, `StdDev`, `Gradient`, `Warnings` and `IsAvailable`. The method `<Name>Propagate` takes spans and a correlation matrix. Plain calls do not change. `tools/gen_csharp_uncertain.py` writes the generated files.
- New guide: [numbers with an uncertainty](docs/guide/numbers-with-an-uncertainty.md) shows the plain and the uncertain call side by side in each language. The README has a later section with a short example. The function list says, for each function, which limits and corners give a warning. Plain calls do not change.
- Gate: when `gnatcheck` fails, the Ada step prints each finding (file, line, column and rule) from `gnatcheck.out` and no longer stops with no reason; the old `gnatcheck.out` is deleted before each run.
- New in Excel (Office.js add-in and XLL): a `_U` twin for each of 39 in-scope functions, for example `CHEMPROPS.CG_TC_U(1.5, 0.1)`. It takes the inputs, then one standard deviation for each input, and returns a row of value, std_dev and note. Existing formulas do not change.
- New in Perl: each in-scope scalar function takes `{ value => ..., std_dev => ... }` records in place of numbers, in the same argument order, and gives `{ value, std_dev, gradient }`. Plain calls do not change.

- Add a gate test that every function with an uncertainty form in the C header has a measured form in Ada, and add a plain and a measured call example for each to the Ada page.

- New in Ada: `Measured` overloads (value, standard deviation, gradient and note) for 19 more functions: `Cg_Tc`, `Cg_Pc`, `Cg_Vc`, `Cg_Tb`, `Cg_Tm`, `Cg_Omega`, `Rackett_Volume`, `Rackett_Volume_Ref`, `Costald_Volume`, the nine `Joback_*` sums functions and `Lydersen_Tc`. 
- New in Ada: `Measured` overloads for the remaining functions of the C header: `Lydersen_Pc`, `Lydersen_Vc`, `Lorentz_Sigma`, `Berthelot_Epsilon`, the five `Transport` functions, `Watson_Enthalpy`, `Pitzer_Enthalpy`, `Riedel_Enthalpy`, `Chen_Enthalpy`, `Lee_Kesler_Pressure`, `Ambrose_Walton_Pressure`, `Acentric_Factor`, `Lee_Kesler_Acentric` and `Record_Eval`. Plain calls are unchanged.
- New in Python: the wheels workflow builds a source package that needs no built C library (`pip` builds it on any platform with Rust), and wheels for free-threaded Python 3.14t. Both are not on PyPI yet.
- New in Java: `Measured` overloads with the same method name for each in-scope function, a `Propagate` method for each, and a README section with plain and measured calls side by side. Plain calls do not change.
- New in the COBOL binding: each scalar function has a paragraph ending in `-U` (copybooks `RMCPUNC`, `RMCPUNL`, `RMCPUNP`) that takes the inputs in plain order, calls the C `_propagate` function with tables by reference and gives the value, `std_dev`, gradient and note (`NOTE-TEXT-U`). Plain calls do not change.
- New in R: a user page at `r/README.md` with install, one example with its real output, how to read an error and each function; the gate now builds the package and runs its tests (the account email in DESCRIPTION is set so the package installs).
- New in the Fortran binding: the module `ricemath_chemprops_uncertain` gives each scalar function a generic of the same name that takes `measured` numbers (`value`, `std_dev`) in plain order, with an optional correlation matrix, and returns the value, the standard deviation, the gradient and a note (`note_text`). Plain calls do not change.
- New: the C release has archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 on Linux and Windows. The normal archive stays baseline.
- New in JavaScript and WebAssembly: each in-scope scalar member takes `{ value, stdDev }` records in place of numbers, in the same argument order, and gives `value`, `stdDev`, `gradient`, `warnings` and `nearLimitInputs`; `propagate(name, values, correlation)` takes a correlation matrix. Plain calls do not change. The module exports `rm_chemprops_wasm_propagate`.

- New in the R package: the 38 scalar functions that have a C `_propagate` entry accept S3 objects of class `uncertain` mixed with plain numbers, in the existing argument order. The class supplies `nominal()`, `std_dev()`, optionally `covariance()`, and its own operators; no new Imports entry. Results are rebuilt from the nominal value and the full gradient. A near-limit input signals a `near_limit` warning; an unavailable output or a bad `std_dev` is a `chemprops_error`. Array inputs reject uncertain numbers with a `chemprops_error`. Plain calls are unchanged.

- New in the Ada port: `Antoine_Pressure` and `Antoine_Temperature` take measured numbers (`Measured` with `Value` and `Std_Dev`) under the same name, with an optional correlation matrix, a gradient and a note for each output. Plain calls are unchanged. The other functions follow.

- New in the C library: each in-scope function has a `_u` form (one `rm_measured` for each input) and a `_propagate` form (arrays of values and standard deviations, an optional correlation matrix, the full gradient), in `double` and `_f32`. The result is an `rm_measured_out` with a note: 0, or kind + 256 * (input position + 1). `rm_chemprops_note_text` gives the text of the kind. These declarations are in the optional header `ricemath_chemprops_uncertain.h`, which includes the unchanged plain header and ships in the release archive. The plain functions are unchanged.

- New: a C# and .NET package, `RiceMath.ChemProps`, in `csharp/`. It calls the C library and has a method for every function except the two that split a status code.

- New in the Rust crate: the temperature for a given value of the Wagner and DIPPR forms (`inverse` module), and the Kay and Lorentz-Berthelot mixture rules (`mixture` module).
- New in the Go module: the same 14 functions (`WagnerTemperature`, `Wagner36Temperature`, `Dippr100Temperature` to `Dippr107Temperature`, `KayTc`, `KayPc`, `KayOmega`, `LorentzSigma`, `BerthelotEpsilon`).

- New in the Go module: `U` and `Propagate` forms with a standard deviation for the 19 remaining scalar functions in scope of `docs/uncertainty-scope.md` (`LydersenPc` to `ChenEnthalpy`), so all 39 have both forms. The plain functions do not change.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- With the optional `simd` feature, batch polynomials use NEON on ARM64.
- Results keep the scalar bits for both `f32` and `f64` inputs.

## Python 0.1.1 (2026-12-11)

- The package `pyrmathchemprops` is on PyPI.
- It gives the same functions as the Rust crate. Errors are Python exceptions.
- It has a documented example.

## JavaScript 0.1.1 (2026-12-10)

- The package `@ricemath/chem-props` is on npm.
- It runs the WebAssembly module of the library from Node and from a browser.
- It has a documented example for Node and for a browser.

## Rust 0.1.1 (2026-12-08)

- Patch release of the crate `ricemath-chem-props` on crates.io.
- The functions do not change from release 0.1.0.

## Rust 0.1.0 (2026-12-07)

- First release of the crate `ricemath-chem-props` on crates.io.
- Pure-component correlations for `f32` and `f64`. The crate has no allocation, needs only `libm`, and works with `no_std`.
- The crate holds no property data. You give all coefficients and group contributions.
- Shared items: `Float`, `Error`, `Compound`, `Form`, `Record`, `GAS_CONSTANT`, `INCHIKEY_LEN`, `VERSION` and the format check `is_inchikey`.
- 59 functions:
  - Vapor pressure: `antoine_pressure`, `antoine_temperature`, `wagner_pressure`, `wagner36_pressure`, `lee_kesler_pressure`, `ambrose_walton_pressure`, `acentric_factor`, `lee_kesler_acentric`.
  - DIPPR equation forms: `dippr_100`, `dippr_101`, `dippr_102`, `dippr_104`, `dippr_105`, `dippr_106`, `dippr_107`.
  - Heat capacity, enthalpy and entropy: `nasa7_cp_r`, `nasa7_h_rt`, `nasa7_s_r`, `nasa9_cp_r`, `nasa9_h_rt`, `nasa9_s_r`, `shomate_cp`, `shomate_enthalpy`, `shomate_entropy`.
  - Liquid volume: `rackett_volume`, `rackett_volume_ref`, `costald_volume`.
  - Viscosity and thermal conductivity: `letsou_stiel_viscosity`, `chapman_enskog_viscosity`, `sato_riedel_conductivity`, `eucken_conductivity`, `eucken_modified_conductivity`.
  - Enthalpy of vaporization: `watson_enthalpy`, `pitzer_enthalpy`, `riedel_enthalpy`, `chen_enthalpy`.
  - Group contributions: `group_sum`, `joback_tb`, `joback_tm`, `joback_tc`, `joback_pc`, `joback_vc`, `joback_hf`, `joback_gf`, `joback_hvap`, `joback_hfus`, `joback_cp`, `joback_viscosity`, `lydersen_tc`, `lydersen_pc`, `lydersen_vc`, `cg_tc`, `cg_pc`, `cg_vc`, `cg_tb`, `cg_tm`, `cg_omega`.
  - Coefficient loader: `parse_record`, `record_eval`.
- The functions agree with an independent check on test inputs. The report is `docs/validation-report.json`.
