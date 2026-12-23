# ricemath-chem-props, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-chem-props/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-chem-props/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-chem-props/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-chem-props/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-chem-props/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-chem-props/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/pages/under-construction.md#vb)

`ricemath-chem-props` works out the properties of one pure chemical, such as how hard it pushes out of a liquid or how much heat it takes to warm it. A process engineer needs these numbers to size a pump, a boiler or a distillation column. A student needs them to check a hand calculation.

The library does not hold a table of chemicals. You bring your own numbers for the chemical, and the library does the maths. For example, you know the three Antoine numbers of a liquid and its temperature. You call `rm_chemprops_antoine_pressure`, and it tells you the pressure of the vapor above the liquid at that temperature. The library has the same functions in many languages, and the answers are the same.

This page is for the C interface. It has 123 functions: 60 property functions in a `double` form and in a `float` form (`_f32`), and 3 helpers for errors and the version. It has no formula of its own. It calls the Rust core, and a good result has the same bits as the Rust result. The header also works in C++ (C++11 and later).

## Install

The C library is in this repository. It is not in a package registry, so there is no install command. Build it from a checkout of the repository. You need a Rust toolchain (version 1.85 or newer) and a C compiler.

```sh
cargo build --release -p ricemath-chem-props-capi
```

- **Platforms:** the commands on this page were run on Linux with a C99 compiler. The Rust build also makes a library for other platforms, but this page does not test them.
- **Static library:** `target/release/libricemath_chem_props_capi.a`
- **Shared library:** `target/release/libricemath_chem_props_capi.so`
- **Header (the import line):** `#include "ricemath_chemprops.h"`. The file is `capi/include/ricemath_chemprops.h`. Give its folder to the compiler with `-I capi/include`.

Link a program with the static library:

```sh
cc -std=c99 -I capi/include my_program.c target/release/libricemath_chem_props_capi.a -ldl -lpthread -lm -o my_program
```

Link a program with the shared library:

```sh
cc -std=c99 -I capi/include my_program.c -L target/release -lricemath_chem_props_capi -Wl,-rpath,'$ORIGIN/../release' -o my_program
```

The run path (`rpath`) is relative to the program. For another folder layout, change it to the folder that holds the shared library.

## Prebuilt archives

Prebuilt archives are on the releases page: https://github.com/ricemath/ricemath-chem-props/releases

Each archive is named `ricemath-chem-props-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`

Each archive holds the header `include/ricemath_chemprops.h`, the shared and static libraries in `lib/`, and the license files.

Each release also has a file named `SHA256SUMS.txt`. Put it in the same folder as the archives. Then check the archives:

```sh
sha256sum -c SHA256SUMS.txt
```

## Quick start

Program 1 gets a result. The three Antoine numbers are invented, and they do not describe a real chemical.

<!-- program -->

```c
#include "ricemath_chemprops.h"
#include <stdio.h>

int main(void)
{
    double pressure = 0.0;
    RmChempropsErrorDetail detail = {0};
    /* Antoine numbers a, b, c, then the temperature t in K. The numbers are invented. */
    int32_t code = rm_chemprops_antoine_pressure(4.5, 1500.0, -60.0, 400.0, &pressure, &detail);

    if (code != RM_CHEMPROPS_OK) {
        printf("error %d: %s\n", (int)code, detail.reason);
        return 1;
    }
    printf("pressure = %.15g\n", pressure);
    return 0;
}
```

```text
pressure = 1.22527985738286
```

Program 2 shows an error. The temperature is below 0 K, so the call fails. The program prints the status code and the error detail.

<!-- program -->

```c
#include "ricemath_chemprops.h"
#include <stdio.h>

int main(void)
{
    double pressure = 0.0;
    RmChempropsErrorDetail detail = {0};
    /* The temperature is -1 K, so the call fails. */
    int32_t code = rm_chemprops_antoine_pressure(4.5, 1500.0, -60.0, -1.0, &pressure, &detail);

    if (code != RM_CHEMPROPS_OK) {
        printf("code = %d\n", (int)code);
        printf("kind = %s\n", rm_chemprops_error_kind_name(code));
        printf("position = %d\n", (int)(code / 256 - 1));
        printf("field = %s\n", detail.field);
        printf("reason = %s\n", detail.reason);
        return 1;
    }
    printf("pressure = %.15g\n", pressure);
    return 0;
}
```

```text
code = 1025
kind = invalid_input
position = 3
field = t
reason = t + c must be greater than 0
```

The file [`capi/examples/example.c`](https://github.com/ricemath/ricemath-chem-props/blob/main/capi/examples/example.c) is a longer program with five results and one error.

## Functions

How to call every function:

- A function name is `rm_chemprops_<name>` for `double` and `rm_chemprops_<name>_f32` for `float`. The headings below use `<name>`.
- Every function returns an `int32_t` status. 0 (`RM_CHEMPROPS_OK`) is success.
- The last two arguments are `out` and `detail`. `out` receives the result. The call writes it only on success.
- `detail` may be `NULL`. If it is not `NULL`, the call clears it on success and fills it on failure.
- You own all memory. The library does not allocate. It does not keep a pointer after the call returns. Do not free a text that a helper returns: it is static.
- Every other pointer must not be `NULL`, even for an empty list. It must point to enough readable and aligned memory.
- A list that has a fixed size has no length argument. You must give exactly that number of elements.
- Text is UTF-8 bytes with a `size_t` length. It needs no zero byte at the end.
- Temperatures are in K, pressures in Pa, molar volumes in m³/mol, molar mass in g/mol, viscosities in Pa s and conductivities in W/(m K). Antoine and DIPPR units follow your coefficients.

Index of functions. Each name links to its section.

**Inverse functions and mixture rules:** [`wagner_temperature`](#wagner_temperature), [`wagner36_temperature`](#wagner36_temperature), [`dippr_100_temperature`](#dippr_100_temperature), [`dippr_101_temperature`](#dippr_101_temperature), [`dippr_102_temperature`](#dippr_102_temperature), [`dippr_104_temperature`](#dippr_104_temperature), [`dippr_105_temperature`](#dippr_105_temperature), [`dippr_106_temperature`](#dippr_106_temperature), [`dippr_107_temperature`](#dippr_107_temperature), [`kay_tc`](#kay_tc), [`kay_pc`](#kay_pc), [`kay_omega`](#kay_omega), [`lorentz_sigma`](#lorentz_sigma), [`berthelot_epsilon`](#berthelot_epsilon).

**Vapor pressure and boiling:** [`antoine_pressure`](#antoine_pressure), [`antoine_temperature`](#antoine_temperature), [`wagner_pressure`](#wagner_pressure), [`wagner36_pressure`](#wagner36_pressure), [`lee_kesler_pressure`](#lee_kesler_pressure), [`ambrose_walton_pressure`](#ambrose_walton_pressure), [`acentric_factor`](#acentric_factor), [`lee_kesler_acentric`](#lee_kesler_acentric)

**Liquid volume:** [`rackett_volume`](#rackett_volume), [`rackett_volume_ref`](#rackett_volume_ref), [`costald_volume`](#costald_volume)

**Enthalpy of vaporization:** [`watson_enthalpy`](#watson_enthalpy), [`pitzer_enthalpy`](#pitzer_enthalpy), [`riedel_enthalpy`](#riedel_enthalpy), [`chen_enthalpy`](#chen_enthalpy)

**DIPPR equation forms:** [`dippr_100`](#dippr_100), [`dippr_101`](#dippr_101), [`dippr_102`](#dippr_102), [`dippr_104`](#dippr_104), [`dippr_105`](#dippr_105), [`dippr_106`](#dippr_106), [`dippr_107`](#dippr_107)

**Ideal-gas heat capacity, enthalpy and entropy:** [`nasa7_cp_r`](#nasa7_cp_r), [`nasa7_h_rt`](#nasa7_h_rt), [`nasa7_s_r`](#nasa7_s_r), [`nasa9_cp_r`](#nasa9_cp_r), [`nasa9_h_rt`](#nasa9_h_rt), [`nasa9_s_r`](#nasa9_s_r), [`shomate_cp`](#shomate_cp), [`shomate_enthalpy`](#shomate_enthalpy), [`shomate_entropy`](#shomate_entropy)

**Viscosity and thermal conductivity:** [`letsou_stiel_viscosity`](#letsou_stiel_viscosity), [`chapman_enskog_viscosity`](#chapman_enskog_viscosity), [`sato_riedel_conductivity`](#sato_riedel_conductivity), [`eucken_conductivity`](#eucken_conductivity), [`eucken_modified_conductivity`](#eucken_modified_conductivity)

**Group contributions:** [`group_sum`](#group_sum), [`joback_tb`](#joback_tb), [`joback_tm`](#joback_tm), [`joback_tc`](#joback_tc), [`joback_pc`](#joback_pc), [`joback_vc`](#joback_vc), [`joback_hf`](#joback_hf), [`joback_gf`](#joback_gf), [`joback_hvap`](#joback_hvap), [`joback_hfus`](#joback_hfus), [`joback_cp`](#joback_cp), [`joback_viscosity`](#joback_viscosity), [`lydersen_tc`](#lydersen_tc), [`lydersen_pc`](#lydersen_pc), [`lydersen_vc`](#lydersen_vc), [`cg_tc`](#cg_tc), [`cg_pc`](#cg_pc), [`cg_vc`](#cg_vc), [`cg_tb`](#cg_tb), [`cg_tm`](#cg_tm), [`cg_omega`](#cg_omega)

**Coefficient loader:** [`parse_record`](#parse_record), [`record_eval`](#record_eval)

**Compound names:** [`is_inchikey`](#is_inchikey)

Helpers: [`rm_chemprops_error_kind`](#helpers), [`rm_chemprops_error_kind_name`](#helpers), [`rm_chemprops_version`](#helpers).

### `wagner_temperature`

Array layout: `rm_chemprops_wagner_temperature` (array: 4 elements).

- **Call:** `rm_chemprops_wagner_temperature(a0, 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0, &out, &detail)`
- **In plain words:** Finds the temperature that gives the requested vapor pressure.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Temperature in K. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {-7.8, 1.6, -2.1, -2.9};
double out;
int32_t status = rm_chemprops_wagner_temperature(a0, 560.0, 4500000.0, 302.9397268897334, 200.0, 450.0, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The `rm_chemprops_wagner_temperature_f32` export takes float inputs and output with the same argument order.

### `wagner36_temperature`

Array layout: `rm_chemprops_wagner36_temperature` (array: 4 elements).

- **Call:** `rm_chemprops_wagner36_temperature(a0, 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0, &out, &detail)`
- **In plain words:** Finds the temperature that gives the requested vapor pressure.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Temperature in K. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {-7.8, 1.6, -2.1, -2.9};
double out;
int32_t status = rm_chemprops_wagner36_temperature(a0, 560.0, 4500000.0, 463.5082105653022, 200.0, 450.0, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The `rm_chemprops_wagner36_temperature_f32` export takes float inputs and output with the same argument order.

### `dippr_100_temperature`

Array layout: `rm_chemprops_dippr_100_temperature` (array: 5 elements).

- **Call:** `rm_chemprops_dippr_100_temperature(a0, 127.0, 200.0, 450.0, &out, &detail)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Temperature in K. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {2.0, 0.5, 0.0, 0.0, 0.0};
double out;
int32_t status = rm_chemprops_dippr_100_temperature(a0, 127.0, 200.0, 450.0, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The `rm_chemprops_dippr_100_temperature_f32` export takes float inputs and output with the same argument order.

### `dippr_101_temperature`

Array layout: `rm_chemprops_dippr_101_temperature` (array: 5 elements).

- **Call:** `rm_chemprops_dippr_101_temperature(a0, 1.8221188003905089, 200.0, 450.0, &out, &detail)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Temperature in K. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {1.0, -100.0, 0.0, 0.0, 0.0};
double out;
int32_t status = rm_chemprops_dippr_101_temperature(a0, 1.8221188003905089, 200.0, 450.0, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The `rm_chemprops_dippr_101_temperature_f32` export takes float inputs and output with the same argument order.

### `dippr_102_temperature`

Array layout: `rm_chemprops_dippr_102_temperature` (array: 4 elements).

- **Call:** `rm_chemprops_dippr_102_temperature(a0, 250.0, 200.0, 450.0, &out, &detail)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Temperature in K. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {1.0, 1.0, 0.0, 0.0};
double out;
int32_t status = rm_chemprops_dippr_102_temperature(a0, 250.0, 200.0, 450.0, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The `rm_chemprops_dippr_102_temperature_f32` export takes float inputs and output with the same argument order.

### `dippr_104_temperature`

Array layout: `rm_chemprops_dippr_104_temperature` (array: 5 elements).

- **Call:** `rm_chemprops_dippr_104_temperature(a0, 1.4, 200.0, 450.0, &out, &detail)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Temperature in K. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {1.0, 100.0, 0.0, 0.0, 0.0};
double out;
int32_t status = rm_chemprops_dippr_104_temperature(a0, 1.4, 200.0, 450.0, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The `rm_chemprops_dippr_104_temperature_f32` export takes float inputs and output with the same argument order.

### `dippr_105_temperature`

Array layout: `rm_chemprops_dippr_105_temperature` (array: 4 elements).

- **Call:** `rm_chemprops_dippr_105_temperature(a0, 13.008606632701007, 200.0, 450.0, &out, &detail)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Temperature in K. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {1.0, 0.25, 600.0, 0.3};
double out;
int32_t status = rm_chemprops_dippr_105_temperature(a0, 13.008606632701007, 200.0, 450.0, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The `rm_chemprops_dippr_105_temperature_f32` export takes float inputs and output with the same argument order.

### `dippr_106_temperature`

Array layout: `rm_chemprops_dippr_106_temperature` (array: 5 elements).

- **Call:** `rm_chemprops_dippr_106_temperature(a0, 600.0, 0.4253486341099755, 200.0, 450.0, &out, &detail)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Temperature in K. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {0.5, 0.3, 0.0, 0.0, 0.0};
double out;
int32_t status = rm_chemprops_dippr_106_temperature(a0, 600.0, 0.4253486341099755, 200.0, 450.0, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The `rm_chemprops_dippr_106_temperature_f32` export takes float inputs and output with the same argument order.

### `dippr_107_temperature`

Array layout: `rm_chemprops_dippr_107_temperature` (array: 5 elements).

- **Call:** `rm_chemprops_dippr_107_temperature(a0, 31.408731935228438, 200.0, 450.0, &out, &detail)`
- **In plain words:** Finds the temperature that gives the requested DIPPR property value.
- **Inputs:** Finite coefficients; positive finite temperature bounds t_lo < t_hi, in K. The target uses the forward function units. Wagner also takes positive tc (K), pc and p in the same pressure units; t_hi <= tc. DIPPR 106 takes positive tc (K) and t_hi <= tc. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Temperature in K. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports the first invalid argument. No value reports a target outside the range, a form that is not strictly monotone on the sampled range, or an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {1.0, 100.0, 500.0, 0.0, 300.0};
double out;
int32_t status = rm_chemprops_dippr_107_temperature(a0, 31.408731935228438, 200.0, 450.0, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
250.000000
```

- **Method:** The core inverse uses a 64-interval monotonicity check and bracketed bisection. The `rm_chemprops_dippr_107_temperature_f32` export takes float inputs and output with the same argument order.

### `kay_tc`

- **Call:** `rm_chemprops_kay_tc(a0, 2, a1, 2, &out, &detail)`
- **In plain words:** Combines component values with mole fractions.
- **Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Critical temperature in K. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {0.25, 0.75};
double a1[] = {400.0, 520.0};
double out;
int32_t status = rm_chemprops_kay_tc(a0, 2, a1, 2, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
490.000000
```

- **Method:** The core applies the Kay weighted sum. The `rm_chemprops_kay_tc_f32` export takes float inputs and output with the same argument order.

### `kay_pc`

- **Call:** `rm_chemprops_kay_pc(a0, 2, a1, 2, &out, &detail)`
- **In plain words:** Combines component values with mole fractions.
- **Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Critical pressure in the units of pc. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {0.25, 0.75};
double a1[] = {4000000.0, 3100000.0};
double out;
int32_t status = rm_chemprops_kay_pc(a0, 2, a1, 2, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
3325000.000000
```

- **Method:** The core applies the Kay weighted sum. The `rm_chemprops_kay_pc_f32` export takes float inputs and output with the same argument order.

### `kay_omega`

- **Call:** `rm_chemprops_kay_omega(a0, 2, a1, 2, &out, &detail)`
- **In plain words:** Combines component values with mole fractions.
- **Inputs:** Equal nonempty arrays x and component values. Mole fractions are nonnegative and sum to 1 within the core tolerance; all inputs are finite. Component tc (K) and pc (one consistent pressure unit) are positive; omega is dimensionless and may be negative. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Dimensionless acentric factor. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c
double a0[] = {0.25, 0.75};
double a1[] = {0.1, 0.3};
double out;
int32_t status = rm_chemprops_kay_omega(a0, 2, a1, 2, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
0.250000
```

- **Method:** The core applies the Kay weighted sum. The `rm_chemprops_kay_omega_f32` export takes float inputs and output with the same argument order.

### `lorentz_sigma`

- **Call:** `rm_chemprops_lorentz_sigma(3.0, 4.0, &out, &detail)`
- **In plain words:** Combines the two component sizes.
- **Inputs:** Two positive finite sizes in one unit. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Size in the units of sigma_i and sigma_j. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c

double out;
int32_t status = rm_chemprops_lorentz_sigma(3.0, 4.0, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
3.500000
```

- **Method:** The core applies the Lorentz arithmetic mean. The `rm_chemprops_lorentz_sigma_f32` export takes float inputs and output with the same argument order.

### `berthelot_epsilon`

- **Call:** `rm_chemprops_berthelot_epsilon(100.0, 400.0, 0.0, &out, &detail)`
- **In plain words:** Combines the two component energies with an interaction correction.
- **Inputs:** Positive finite energies in one unit; finite dimensionless k_ij < 1. Arrays must be aligned and readable; outputs must be writable and disjoint. Required pointers must be nonnull, even for empty arrays.
- **Result:** Energy in the units of eps_i and eps_j. Returns status 0 and writes `out` on success.
- **Errors:** Invalid input reports an invalid fraction, length, component value or interaction factor. No value reports an unrepresentable result. A null required pointer returns the null-pointer kind. Failure leaves `out` unchanged. Optional `detail` receives the error field and reason.
- **Example:**

<!-- example -->
```c

double out;
int32_t status = rm_chemprops_berthelot_epsilon(100.0, 400.0, 0.0, &out, NULL);
if (status != 0) abort();
printf("%.6f\n", out);
```

```text
200.000000
```

- **Method:** The core applies the Berthelot geometric mean and interaction factor. The `rm_chemprops_berthelot_epsilon_f32` export takes float inputs and output with the same argument order.

### `antoine_pressure`

- **In plain words:** Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.
- **Call:**

  ```c
  int32_t rm_chemprops_antoine_pressure(double a, double b, double c, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_antoine_pressure_f32(float a, float b, float c, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` | unit of your numbers | the Antoine numbers | finite; their unit follows your source |
  | `b` | `double` | unit of your numbers | the Antoine numbers | finite; their unit follows your source |
  | `c` | `double` | unit of your numbers | the Antoine numbers | finite; their unit follows your source |
  | `t` | `double` | unit of your numbers | the temperature, in the unit of your numbers | finite, and `t + c` must be above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The vapor pressure, in the pressure unit of your numbers. It goes to `*out` (unit: Pa).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not a finite number, `t + c` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_antoine_pressure(4.5, 1500.0, -60.0, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("antoine_pressure = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_antoine_pressure_f32(4.5F, 1500.0F, -60.0F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("antoine_pressure_f32 = %.6g\n", (double)result_f32);
}
```

```text
antoine_pressure = 0.212611233389966
antoine_pressure_f32 = 0.212611
```

- **Method:** The base-10 Antoine equation, `log10(p) = a - b / (t + c)`.

### `antoine_temperature`

- **In plain words:** Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.
- **Call:**

  ```c
  int32_t rm_chemprops_antoine_temperature(double a, double b, double c, double p, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_antoine_temperature_f32(float a, float b, float c, float p, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `double` | none | the Antoine numbers | finite |
  | `b` | `double` | none | the Antoine numbers | finite |
  | `c` | `double` | none | the Antoine numbers | finite |
  | `p` | `double` | unit of your numbers | the pressure, in the unit of your numbers | finite, above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The temperature, in the unit of your numbers. It goes to `*out` (unit: K).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not a finite number, `p` is 0 or less, or no temperature with `t + c` above 0 gives that pressure. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_antoine_temperature(4.5, 1500.0, -60.0, 1000.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("antoine_temperature = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_antoine_temperature_f32(4.5F, 1500.0F, -60.0F, 1000.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("antoine_temperature_f32 = %.6g\n", (double)result_f32);
}
```

```text
antoine_temperature = 1060
antoine_temperature_f32 = 1060
```

- **Method:** The Antoine equation solved for the temperature, `t = b / (a - log10(p)) - c`.

### `wagner_pressure`

- **In plain words:** Tells you the vapor pressure of a liquid from its critical point and four Wagner numbers. Use it when you have a Wagner fit and not an Antoine fit.
- **Call:**

  ```c
  int32_t rm_chemprops_wagner_pressure(const double *coef, double tc, double pc, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_wagner_pressure_f32(const float *coef, float tc, float pc, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coef` | `const double *` | none | four Wagner numbers `[A, B, C, D]` | exactly 4 readable elements; not null; finite, no unit |
  | `tc` | `double` | K | critical temperature in K | finite, above 0 |
  | `pc` | `double` | none | critical pressure | finite, above 0 |
  | `t` | `double` | K | temperature in K | finite, above 0, not above `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The vapor pressure, in the unit of `pc`. At `t = tc` the result is `pc`. It goes to `*out` (unit: Pa).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double coef[4] = {-7.0, 1.5, -2.0, -3.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_wagner_pressure(coef, 600.0, 4000000.0, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("wagner_pressure = %.15g\n", result);
}

const float coef_f32[4] = {-7.0F, 1.5F, -2.0F, -3.0F};
float result_f32 = 0.0F;
if (rm_chemprops_wagner_pressure_f32(coef_f32, 600.0F, 4000000.0F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("wagner_pressure_f32 = %.6g\n", (double)result_f32);
}
```

```text
wagner_pressure = 34358.2376076228
wagner_pressure_f32 = 34358.2
```

- **Method:** The Wagner equation with the powers 1, 1.5, 2.5 and 5 of the distance from the critical point.

### `wagner36_pressure`

- **In plain words:** Tells you the vapor pressure from the critical point and four Wagner numbers of the second form. Use it when your Wagner fit is of the 3-6 form.
- **Call:**

  ```c
  int32_t rm_chemprops_wagner36_pressure(const double *coef, double tc, double pc, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_wagner36_pressure_f32(const float *coef, float tc, float pc, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `coef` | `const double *` | none | four Wagner numbers `[A, B, C, D]` | exactly 4 readable elements; not null; finite, no unit |
  | `tc` | `double` | K | critical temperature in K | finite, above 0 |
  | `pc` | `double` | none | critical pressure | finite, above 0 |
  | `t` | `double` | K | temperature in K | finite, above 0, not above `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The vapor pressure, in the unit of `pc`. It goes to `*out` (unit: Pa).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double coef[4] = {-7.0, 1.5, -2.0, -3.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_wagner36_pressure(coef, 600.0, 4000000.0, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("wagner36_pressure = %.15g\n", result);
}

const float coef_f32[4] = {-7.0F, 1.5F, -2.0F, -3.0F};
float result_f32 = 0.0F;
if (rm_chemprops_wagner36_pressure_f32(coef_f32, 600.0F, 4000000.0F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("wagner36_pressure_f32 = %.6g\n", (double)result_f32);
}
```

```text
wagner36_pressure = 40883.4972537803
wagner36_pressure_f32 = 40883.5
```

- **Method:** The Wagner equation with the powers 1, 1.5, 3 and 6 of the distance from the critical point.

### `lee_kesler_pressure`

- **In plain words:** Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.
- **Call:**

  ```c
  int32_t rm_chemprops_lee_kesler_pressure(double tc, double pc, double omega, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lee_kesler_pressure_f32(float tc, float pc, float omega, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `pc` | `double` | Pa | critical pressure in Pa | above 0 |
  | `omega` | `double` | none | acentric factor | finite |
  | `t` | `double` | K | temperature in K | above 0, not above `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The vapor pressure in Pa. It goes to `*out` (unit: Pa).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_lee_kesler_pressure(600.0, 4000000.0, 0.3, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("lee_kesler_pressure = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_lee_kesler_pressure_f32(600.0F, 4000000.0F, 0.3F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("lee_kesler_pressure_f32 = %.6g\n", (double)result_f32);
}
```

```text
lee_kesler_pressure = 23631.326377252
lee_kesler_pressure_f32 = 23631.3
```

- **Method:** The Lee-Kesler corresponding-states equation, with the reduced temperature and the acentric factor.

### `ambrose_walton_pressure`

- **In plain words:** Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.
- **Call:**

  ```c
  int32_t rm_chemprops_ambrose_walton_pressure(double tc, double pc, double omega, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_ambrose_walton_pressure_f32(float tc, float pc, float omega, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `pc` | `double` | Pa | critical pressure in Pa | above 0 |
  | `omega` | `double` | none | acentric factor | finite |
  | `t` | `double` | K | temperature in K | above 0, not above `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The vapor pressure in Pa. It goes to `*out` (unit: Pa).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, `tc`, `pc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_ambrose_walton_pressure(600.0, 4000000.0, 0.3, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("ambrose_walton_pressure = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_ambrose_walton_pressure_f32(600.0F, 4000000.0F, 0.3F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("ambrose_walton_pressure_f32 = %.6g\n", (double)result_f32);
}
```

```text
ambrose_walton_pressure = 24328.8913818057
ambrose_walton_pressure_f32 = 24328.9
```

- **Method:** The Ambrose-Walton corresponding-states equation.

### `acentric_factor`

- **In plain words:** Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_acentric_factor(double pc, double psat, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_acentric_factor_f32(float pc, float psat, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `pc` | `double` | none | critical pressure | above 0 |
  | `psat` | `double` | none | vapor pressure at `t = 0.7 tc`, in the same unit as `pc` | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The acentric factor. It has no unit. It goes to `*out` (unit: see below).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `pc` or `psat` is not finite or is 0 or less. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_acentric_factor(4000000.0, 400000.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("acentric_factor = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_acentric_factor_f32(4000000.0F, 400000.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("acentric_factor_f32 = %.6g\n", (double)result_f32);
}
```

```text
acentric_factor = 0
acentric_factor_f32 = 0
```

- **Method:** The definition, `omega = -log10(psat / pc) - 1`.

### `lee_kesler_acentric`

- **In plain words:** Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_lee_kesler_acentric(double tc, double pc, double tb, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lee_kesler_acentric_f32(float tc, float pc, float tb, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `pc` | `double` | Pa | critical pressure in Pa | above 0 |
  | `tb` | `double` | K | normal boiling point in K | above 0, below `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The acentric factor. It has no unit. It goes to `*out` (unit: see below).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_lee_kesler_acentric(600.0, 4000000.0, 400.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("lee_kesler_acentric = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_lee_kesler_acentric_f32(600.0F, 4000000.0F, 400.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("lee_kesler_acentric_f32 = %.6g\n", (double)result_f32);
}
```

```text
lee_kesler_acentric = 0.358255517248763
lee_kesler_acentric_f32 = 0.358256
```

- **Method:** The Lee-Kesler equation solved for the acentric factor at the normal boiling point.

### `rackett_volume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.
- **Call:**

  ```c
  int32_t rm_chemprops_rackett_volume(double tc, double pc, double zra, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_rackett_volume_f32(float tc, float pc, float zra, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `pc` | `double` | Pa | critical pressure in Pa | above 0 |
  | `zra` | `double` | none | the Rackett factor | above 0, no unit |
  | `t` | `double` | K | temperature in K | above 0, not above `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The molar volume in m³/mol. It goes to `*out` (unit: m^3/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, one is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_rackett_volume(600.0, 4000000.0, 0.27, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("rackett_volume = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_rackett_volume_f32(600.0F, 4000000.0F, 0.27F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("rackett_volume_f32 = %.6g\n", (double)result_f32);
}
```

```text
rackett_volume = 0.000121477030704707
rackett_volume_f32 = 0.000121477
```

- **Method:** The Spencer-Danner form of the Rackett equation.

### `rackett_volume_ref`

- **In plain words:** Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_rackett_volume_ref(double tc, double zra, double t_ref, double v_ref, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_rackett_volume_ref_f32(float tc, float zra, float t_ref, float v_ref, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `zra` | `double` | none | the Rackett factor | above 0 |
  | `t_ref` | `double` | K | the known temperature in K | above 0, not above `tc` |
  | `v_ref` | `double` | m³/mol | the volume at `t_ref` in m³/mol | above 0 |
  | `t` | `double` | K | new temperature in K | above 0, not above `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The molar volume at `t` in m³/mol. It goes to `*out` (unit: m^3/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, one is 0 or less, `t_ref` or `t` is above `tc`, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_rackett_volume_ref(600.0, 0.27, 300.0, 0.0001, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("rackett_volume_ref = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_rackett_volume_ref_f32(600.0F, 0.27F, 300.0F, 0.0001F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("rackett_volume_ref_f32 = %.6g\n", (double)result_f32);
}
```

```text
rackett_volume_ref = 0.000105603270529398
rackett_volume_ref_f32 = 0.000105603
```

- **Method:** The Rackett equation, scaled by the known volume at the reference temperature.

### `costald_volume`

- **In plain words:** Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.
- **Call:**

  ```c
  int32_t rm_chemprops_costald_volume(double tc, double v_star, double omega, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_costald_volume_f32(float tc, float v_star, float omega, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `v_star` | `double` | m³/mol | the characteristic volume in m³/mol | above 0 |
  | `omega` | `double` | none | acentric factor | finite |
  | `t` | `double` | K | temperature in K. The ratio `t / tc` must be from 0.25 to 0.95 | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The molar volume in m³/mol. It goes to `*out` (unit: m^3/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, `tc`, `v_star` or `t` is 0 or less, `t / tc` is outside 0.25 to 0.95, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_costald_volume(600.0, 0.00015, 0.3, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("costald_volume = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_costald_volume_f32(600.0F, 0.00015F, 0.3F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("costald_volume_f32 = %.6g\n", (double)result_f32);
}
```

```text
costald_volume = 5.33075597324001e-05
costald_volume_f32 = 5.33076e-05
```

- **Method:** The COSTALD equation of Hankinson and Thomson.

### `watson_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_watson_enthalpy(double tc, double t_ref, double h_ref, double n, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_watson_enthalpy_f32(float tc, float t_ref, float h_ref, float n, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `t_ref` | `double` | K | the known temperature in K | above 0, below `tc` |
  | `h_ref` | `double` | J/mol | the heat at `t_ref` in J/mol | above 0 |
  | `n` | `double` | none | the Watson exponent | above 0; 0.38 is common |
  | `t` | `double` | K | new temperature in K | above 0, not above `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The enthalpy of vaporization at `t`, in the unit of `h_ref`. It goes to `*out` (unit: the unit of `h_ref`).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, one is 0 or less, `t_ref` is not below `tc`, `t` is above `tc`, or the result is below 0. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_watson_enthalpy(600.0, 300.0, 30000.0, 0.38, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("watson_enthalpy = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_watson_enthalpy_f32(600.0F, 300.0F, 30000.0F, 0.38F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("watson_enthalpy_f32 = %.6g\n", (double)result_f32);
}
```

```text
watson_enthalpy = 27991.9002091196
watson_enthalpy_f32 = 27991.9
```

- **Method:** The Watson scaling law, `h = h_ref ((tc - t) / (tc - t_ref))^n`.

### `pitzer_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.
- **Call:**

  ```c
  int32_t rm_chemprops_pitzer_enthalpy(double tc, double omega, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_pitzer_enthalpy_f32(float tc, float omega, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `omega` | `double` | none | acentric factor | finite |
  | `t` | `double` | K | temperature in K | above 0, not above `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The enthalpy of vaporization in J/mol. It goes to `*out` (unit: J/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result is below 0. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_pitzer_enthalpy(600.0, 0.3, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("pitzer_enthalpy = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_pitzer_enthalpy_f32(600.0F, 0.3F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("pitzer_enthalpy_f32 = %.6g\n", (double)result_f32);
}
```

```text
pitzer_enthalpy = 36901.1201824238
pitzer_enthalpy_f32 = 36901.1
```

- **Method:** The Pitzer corresponding-states equation.

### `riedel_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.
- **Call:**

  ```c
  int32_t rm_chemprops_riedel_enthalpy(double tc, double pc, double tb, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_riedel_enthalpy_f32(float tc, float pc, float tb, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `pc` | `double` | Pa | critical pressure in Pa | above 0 |
  | `tb` | `double` | K | normal boiling point in K | above 0, below `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The enthalpy of vaporization at `tb` in J/mol. It goes to `*out` (unit: J/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_riedel_enthalpy(600.0, 4000000.0, 400.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("riedel_enthalpy = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_riedel_enthalpy_f32(600.0F, 4000000.0F, 400.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("riedel_enthalpy_f32 = %.6g\n", (double)result_f32);
}
```

```text
riedel_enthalpy = 36938.1420201458
riedel_enthalpy_f32 = 36938.1
```

- **Method:** The Riedel equation.

### `chen_enthalpy`

- **In plain words:** Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.
- **Call:**

  ```c
  int32_t rm_chemprops_chen_enthalpy(double tc, double pc, double tb, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_chen_enthalpy_f32(float tc, float pc, float tb, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `pc` | `double` | Pa | critical pressure in Pa | above 0 |
  | `tb` | `double` | K | normal boiling point in K | above 0, below `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The enthalpy of vaporization at `tb` in J/mol. It goes to `*out` (unit: J/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, one is 0 or less, `tb` is not below `tc`, or the result is below 0. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_chen_enthalpy(600.0, 4000000.0, 400.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("chen_enthalpy = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_chen_enthalpy_f32(600.0F, 4000000.0F, 400.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("chen_enthalpy_f32 = %.6g\n", (double)result_f32);
}
```

```text
chen_enthalpy = 36530.3752806678
chen_enthalpy_f32 = 36530.4
```

- **Method:** The Chen equation.

### `dippr_100`

- **In plain words:** Works out a property at a temperature from a polynomial. It is a plain sum of powers of the temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_dippr_100(const double *c, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_dippr_100_f32(const float *c, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `const double *` | none | five coefficients `[A, B, C, D, E]` | exactly 5 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The property, in the unit of your coefficients. It goes to `*out` (unit: caller coefficient units).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double c[5] = {2.0, 0.5, 0.0, 0.0, 0.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_dippr_100(c, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_100 = %.15g\n", result);
}

const float c_f32[5] = {2.0F, 0.5F, 0.0F, 0.0F, 0.0F};
float result_f32 = 0.0F;
if (rm_chemprops_dippr_100_f32(c_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_100_f32 = %.6g\n", (double)result_f32);
}
```

```text
dippr_100 = 177
dippr_100_f32 = 177
```

- **Method:** DIPPR form 100, `A + B t + C t² + D t³ + E t⁴`.

### `dippr_101`

- **In plain words:** Works out a property that changes by a large factor with temperature, such as vapor pressure or viscosity of a liquid.
- **Call:**

  ```c
  int32_t rm_chemprops_dippr_101(const double *c, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_dippr_101_f32(const float *c, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `const double *` | none | five coefficients `[A, B, C, D, E]` | exactly 5 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The property, in the unit of your coefficients. It is always above 0. It goes to `*out` (unit: caller coefficient units).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result is 0 or less or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double c[5] = {50.0, -5000.0, -5.0, 1e-06, 2.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_dippr_101(c, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_101 = %.15g\n", result);
}

const float c_f32[5] = {50.0F, -5000.0F, -5.0F, 1e-06F, 2.0F};
float result_f32 = 0.0F;
if (rm_chemprops_dippr_101_f32(c_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_101_f32 = %.6g\n", (double)result_f32);
}
```

```text
dippr_101 = 697.233207187559
dippr_101_f32 = 697.233
```

- **Method:** DIPPR form 101, `exp(A + B / t + C ln t + D t^E)`.

### `dippr_102`

- **In plain words:** Works out a property of a gas, such as viscosity or thermal conductivity, at a given temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_dippr_102(const double *c, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_dippr_102_f32(const float *c, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `const double *` | none | four coefficients `[A, B, C, D]` | exactly 4 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The property, in the unit of your coefficients. It goes to `*out` (unit: caller coefficient units).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double c[4] = {1e-06, 0.9, 100.0, 0.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_dippr_102(c, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_102 = %.15g\n", result);
}

const float c_f32[4] = {1e-06F, 0.9F, 100.0F, 0.0F};
float result_f32 = 0.0F;
if (rm_chemprops_dippr_102_f32(c_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_102_f32 = %.6g\n", (double)result_f32);
}
```

```text
dippr_102 = 0.000151536331905188
dippr_102_f32 = 0.000151536
```

- **Method:** DIPPR form 102, `A t^B / (1 + C / t + D / t²)`.

### `dippr_104`

- **In plain words:** Works out a property that has terms in inverse powers of the temperature, such as the second virial coefficient of a gas.
- **Call:**

  ```c
  int32_t rm_chemprops_dippr_104(const double *c, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_dippr_104_f32(const float *c, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `const double *` | none | five coefficients `[A, B, C, D, E]` | exactly 5 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The property, in the unit of your coefficients. It goes to `*out` (unit: caller coefficient units).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double c[5] = {0.1, -50.0, 10000000.0, -1000000000.0, 100000000000.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_dippr_104(c, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_104 = %.15g\n", result);
}

const float c_f32[5] = {0.1F, -50.0F, 10000000.0F, -1000000000.0F, 100000000000.0F};
float result_f32 = 0.0F;
if (rm_chemprops_dippr_104_f32(c_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_104_f32 = %.6g\n", (double)result_f32);
}
```

```text
dippr_104 = 0.190379008743184
dippr_104_f32 = 0.190379
```

- **Method:** DIPPR form 104, `A + B / t + C / t³ + D / t⁸ + E / t⁹`.

### `dippr_105`

- **In plain words:** Works out the density of a liquid at a given temperature. You need it to stay at or below the critical temperature of your fit.
- **Call:**

  ```c
  int32_t rm_chemprops_dippr_105(const double *c, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_dippr_105_f32(const float *c, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `const double *` | none | four coefficients `[A, B, C, D]` | exactly 4 readable elements; not null; finite; `B` and `C` above 0 |
  | `t` | `double` | K | temperature in K | above 0, not above `C` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The property, in the unit of your coefficients. It goes to `*out` (unit: caller coefficient units).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `B` or `C` is 0 or less, `t` is 0 or less or above `C`, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double c[4] = {1000.0, 0.25, 500.0, 0.3};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_dippr_105(c, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_105 = %.15g\n", result);
}

const float c_f32[4] = {1000.0F, 0.25F, 500.0F, 0.3F};
float result_f32 = 0.0F;
if (rm_chemprops_dippr_105_f32(c_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_105_f32 = %.6g\n", (double)result_f32);
}
```

```text
dippr_105 = 10509.9988321049
dippr_105_f32 = 10510
```

- **Method:** DIPPR form 105, `A / B^(1 + (1 - t / C)^D)`.

### `dippr_106`

- **In plain words:** Works out a property that falls to zero at the critical temperature, such as the enthalpy of vaporization or the surface tension.
- **Call:**

  ```c
  int32_t rm_chemprops_dippr_106(const double *c, double tc, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_dippr_106_f32(const float *c, float tc, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `const double *` | none | five coefficients `[A, B, C, D, E]` | exactly 5 readable elements; not null; finite |
  | `tc` | `double` | K | critical temperature in K | finite, above 0 |
  | `t` | `double` | K | temperature in K | above 0, not above `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The property, in the unit of your coefficients. It goes to `*out` (unit: caller coefficient units).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient, `tc` or `t` is not finite, `tc` or `t` is 0 or less, `t` is above `tc`, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double c[5] = {100000.0, 0.3, 0.0, 0.0, 0.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_dippr_106(c, 600.0, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_106 = %.15g\n", result);
}

const float c_f32[5] = {100000.0F, 0.3F, 0.0F, 0.0F, 0.0F};
float result_f32 = 0.0F;
if (rm_chemprops_dippr_106_f32(c_f32, 600.0F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_106_f32 = %.6g\n", (double)result_f32);
}
```

```text
dippr_106 = 76901.8216495636
dippr_106_f32 = 76901.8
```

- **Method:** DIPPR form 106, `A (1 - tr)^(B + C tr + D tr² + E tr³)` with `tr = t / tc`.

### `dippr_107`

- **In plain words:** Works out the heat capacity of an ideal gas at a given temperature. Use it when your source gives the Aly-Lee form.
- **Call:**

  ```c
  int32_t rm_chemprops_dippr_107(const double *c, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_dippr_107_f32(const float *c, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `const double *` | none | five coefficients `[A, B, C, D, E]` | exactly 5 readable elements; not null; finite; `C` and `E` above 0 |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The property, in the unit of your coefficients. It goes to `*out` (unit: caller coefficient units).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `C` or `E` is 0 or less, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double c[5] = {30000.0, 30000.0, 1500.0, 30000.0, 700.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_dippr_107(c, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_107 = %.15g\n", result);
}

const float c_f32[5] = {30000.0F, 30000.0F, 1500.0F, 30000.0F, 700.0F};
float result_f32 = 0.0F;
if (rm_chemprops_dippr_107_f32(c_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("dippr_107_f32 = %.6g\n", (double)result_f32);
}
```

```text
dippr_107 = 38895.8024758656
dippr_107_f32 = 38895.8
```

- **Method:** DIPPR form 107, with a `sinh` term and a `cosh` term.

### `nasa7_cp_r`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. You need the 7 NASA numbers of the right temperature range.
- **Call:**

  ```c
  int32_t rm_chemprops_nasa7_cp_r(const double *a, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_nasa7_cp_r_f32(const float *a, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `const double *` | none | seven coefficients | exactly 7 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. `cp / R`. It has no unit. It goes to `*out` (unit: see below).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double a[7] = {3.5, 0.001, 0.0, 0.0, 0.0, -1000.0, 2.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_nasa7_cp_r(a, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa7_cp_r = %.15g\n", result);
}

const float a_f32[7] = {3.5F, 0.001F, 0.0F, 0.0F, 0.0F, -1000.0F, 2.0F};
float result_f32 = 0.0F;
if (rm_chemprops_nasa7_cp_r_f32(a_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa7_cp_r_f32 = %.6g\n", (double)result_f32);
}
```

```text
nasa7_cp_r = 3.85
nasa7_cp_r_f32 = 3.85
```

- **Method:** The NASA 7-term polynomial for heat capacity.

### `nasa7_h_rt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it to find the heat that a gas stream carries.
- **Call:**

  ```c
  int32_t rm_chemprops_nasa7_h_rt(const double *a, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_nasa7_h_rt_f32(const float *a, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `const double *` | none | seven coefficients | exactly 7 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. `h / (R t)`. It has no unit. It goes to `*out` (unit: see below).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double a[7] = {3.5, 0.001, 0.0, 0.0, 0.0, -1000.0, 2.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_nasa7_h_rt(a, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa7_h_rt = %.15g\n", result);
}

const float a_f32[7] = {3.5F, 0.001F, 0.0F, 0.0F, 0.0F, -1000.0F, 2.0F};
float result_f32 = 0.0F;
if (rm_chemprops_nasa7_h_rt_f32(a_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa7_h_rt_f32 = %.6g\n", (double)result_f32);
}
```

```text
nasa7_h_rt = 0.817857142857143
nasa7_h_rt_f32 = 0.817857
```

- **Method:** The NASA 7-term polynomial for enthalpy.

### `nasa7_s_r`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it for balances of energy that need entropy.
- **Call:**

  ```c
  int32_t rm_chemprops_nasa7_s_r(const double *a, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_nasa7_s_r_f32(const float *a, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `const double *` | none | seven coefficients | exactly 7 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. `s / R`. It has no unit. It goes to `*out` (unit: see below).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double a[7] = {3.5, 0.001, 0.0, 0.0, 0.0, -1000.0, 2.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_nasa7_s_r(a, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa7_s_r = %.15g\n", result);
}

const float a_f32[7] = {3.5F, 0.001F, 0.0F, 0.0F, 0.0F, -1000.0F, 2.0F};
float result_f32 = 0.0F;
if (rm_chemprops_nasa7_s_r_f32(a_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa7_s_r_f32 = %.6g\n", (double)result_f32);
}
```

```text
nasa7_s_r = 22.8527660406921
nasa7_s_r_f32 = 22.8528
```

- **Method:** The NASA 7-term polynomial for entropy.

### `nasa9_cp_r`

- **In plain words:** Tells you how much heat an ideal gas needs to warm up by 1 K, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:**

  ```c
  int32_t rm_chemprops_nasa9_cp_r(const double *a, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_nasa9_cp_r_f32(const float *a, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `const double *` | none | nine coefficients | exactly 9 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. `cp / R`. It has no unit. It goes to `*out` (unit: see below).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double a[9] = {0.0, 0.0, 3.5, 0.001, 0.0, 0.0, 0.0, -1000.0, 2.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_nasa9_cp_r(a, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa9_cp_r = %.15g\n", result);
}

const float a_f32[9] = {0.0F, 0.0F, 3.5F, 0.001F, 0.0F, 0.0F, 0.0F, -1000.0F, 2.0F};
float result_f32 = 0.0F;
if (rm_chemprops_nasa9_cp_r_f32(a_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa9_cp_r_f32 = %.6g\n", (double)result_f32);
}
```

```text
nasa9_cp_r = 3.85
nasa9_cp_r_f32 = 3.85
```

- **Method:** The NASA 9-term polynomial for heat capacity.

### `nasa9_h_rt`

- **In plain words:** Tells you the enthalpy of an ideal gas, as a ratio to `R t`. Use it when your source gives 9 NASA numbers.
- **Call:**

  ```c
  int32_t rm_chemprops_nasa9_h_rt(const double *a, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_nasa9_h_rt_f32(const float *a, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `const double *` | none | nine coefficients | exactly 9 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. `h / (R t)`. It has no unit. It goes to `*out` (unit: see below).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double a[9] = {0.0, 0.0, 3.5, 0.001, 0.0, 0.0, 0.0, -1000.0, 2.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_nasa9_h_rt(a, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa9_h_rt = %.15g\n", result);
}

const float a_f32[9] = {0.0F, 0.0F, 3.5F, 0.001F, 0.0F, 0.0F, 0.0F, -1000.0F, 2.0F};
float result_f32 = 0.0F;
if (rm_chemprops_nasa9_h_rt_f32(a_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa9_h_rt_f32 = %.6g\n", (double)result_f32);
}
```

```text
nasa9_h_rt = 0.817857142857143
nasa9_h_rt_f32 = 0.817857
```

- **Method:** The NASA 9-term polynomial for enthalpy.

### `nasa9_s_r`

- **In plain words:** Tells you the entropy of an ideal gas, as a ratio to the gas constant. Use it when your source gives 9 NASA numbers.
- **Call:**

  ```c
  int32_t rm_chemprops_nasa9_s_r(const double *a, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_nasa9_s_r_f32(const float *a, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `const double *` | none | nine coefficients | exactly 9 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. `s / R`. It has no unit. It goes to `*out` (unit: see below).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double a[9] = {0.0, 0.0, 3.5, 0.001, 0.0, 0.0, 0.0, -1000.0, 2.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_nasa9_s_r(a, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa9_s_r = %.15g\n", result);
}

const float a_f32[9] = {0.0F, 0.0F, 3.5F, 0.001F, 0.0F, 0.0F, 0.0F, -1000.0F, 2.0F};
float result_f32 = 0.0F;
if (rm_chemprops_nasa9_s_r_f32(a_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("nasa9_s_r_f32 = %.6g\n", (double)result_f32);
}
```

```text
nasa9_s_r = 22.8527660406921
nasa9_s_r_f32 = 22.8528
```

- **Method:** The NASA 9-term polynomial for entropy.

### `shomate_cp`

- **In plain words:** Tells you how much heat one mole of an ideal gas needs to warm up by 1 K. Use it when your source gives Shomate numbers.
- **Call:**

  ```c
  int32_t rm_chemprops_shomate_cp(const double *c, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_shomate_cp_f32(const float *c, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `const double *` | none | eight coefficients `[A, B, C, D, E, F, G, H]` | exactly 8 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The heat capacity in J/(mol K). It goes to `*out` (unit: J/(mol K)).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double c[8] = {25.0, 5.0, 0.0, 0.0, 0.0, -250.0, 200.0, 0.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_shomate_cp(c, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("shomate_cp = %.15g\n", result);
}

const float c_f32[8] = {25.0F, 5.0F, 0.0F, 0.0F, 0.0F, -250.0F, 200.0F, 0.0F};
float result_f32 = 0.0F;
if (rm_chemprops_shomate_cp_f32(c_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("shomate_cp_f32 = %.6g\n", (double)result_f32);
}
```

```text
shomate_cp = 26.75
shomate_cp_f32 = 26.75
```

- **Method:** The Shomate equation for heat capacity, with `t / 1000` as the variable.

### `shomate_enthalpy`

- **In plain words:** Tells you how much heat one mole of an ideal gas gains when it warms from 298.15 K to the temperature `t`.
- **Call:**

  ```c
  int32_t rm_chemprops_shomate_enthalpy(const double *c, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_shomate_enthalpy_f32(const float *c, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `const double *` | none | eight coefficients | exactly 8 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The enthalpy change from 298.15 K, in kJ/mol. It goes to `*out` (unit: kJ/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double c[8] = {25.0, 5.0, 0.0, 0.0, 0.0, -250.0, 200.0, 0.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_shomate_enthalpy(c, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("shomate_enthalpy = %.15g\n", result);
}

const float c_f32[8] = {25.0F, 5.0F, 0.0F, 0.0F, 0.0F, -250.0F, 200.0F, 0.0F};
float result_f32 = 0.0F;
if (rm_chemprops_shomate_enthalpy_f32(c_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("shomate_enthalpy_f32 = %.6g\n", (double)result_f32);
}
```

```text
shomate_enthalpy = -240.94375
shomate_enthalpy_f32 = -240.944
```

- **Method:** The Shomate equation for enthalpy.

### `shomate_entropy`

- **In plain words:** Tells you the entropy of one mole of an ideal gas at the temperature `t`.
- **Call:**

  ```c
  int32_t rm_chemprops_shomate_entropy(const double *c, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_shomate_entropy_f32(const float *c, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `c` | `const double *` | none | eight coefficients | exactly 8 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The entropy in J/(mol K). It goes to `*out` (unit: J/(mol K)).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A coefficient or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double c[8] = {25.0, 5.0, 0.0, 0.0, 0.0, -250.0, 200.0, 0.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_shomate_entropy(c, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("shomate_entropy = %.15g\n", result);
}

const float c_f32[8] = {25.0F, 5.0F, 0.0F, 0.0F, 0.0F, -250.0F, 200.0F, 0.0F};
float result_f32 = 0.0F;
if (rm_chemprops_shomate_entropy_f32(c_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("shomate_entropy_f32 = %.6g\n", (double)result_f32);
}
```

```text
shomate_entropy = 175.504446887533
shomate_entropy_f32 = 175.504
```

- **Method:** The Shomate equation for entropy.

### `letsou_stiel_viscosity`

- **In plain words:** Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.
- **Call:**

  ```c
  int32_t rm_chemprops_letsou_stiel_viscosity(double tc, double pc, double omega, double mw, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_letsou_stiel_viscosity_f32(float tc, float pc, float omega, float mw, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `pc` | `double` | Pa | critical pressure in Pa | above 0 |
  | `omega` | `double` | none | acentric factor | finite |
  | `mw` | `double` | g/mol | molar mass in g/mol | above 0 |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The viscosity in Pa s. It goes to `*out` (unit: Pa s).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, `tc`, `pc`, `mw` or `t` is 0 or less, or the result is 0 or less (the temperature is above the range of the method). Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_letsou_stiel_viscosity(600.0, 4000000.0, 0.3, 78.0, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("letsou_stiel_viscosity = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_letsou_stiel_viscosity_f32(600.0F, 4000000.0F, 0.3F, 78.0F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("letsou_stiel_viscosity_f32 = %.6g\n", (double)result_f32);
}
```

```text
letsou_stiel_viscosity = 0.000284839691494152
letsou_stiel_viscosity_f32 = 0.00028484
```

- **Method:** The Letsou-Stiel correlation with the reduced temperature.

### `chapman_enskog_viscosity`

- **In plain words:** Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.
- **Call:**

  ```c
  int32_t rm_chemprops_chapman_enskog_viscosity(double mw, double sigma, double eps_k, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_chapman_enskog_viscosity_f32(float mw, float sigma, float eps_k, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | `double` | g/mol | molar mass in g/mol | above 0 |
  | `sigma` | `double` | none | molecule diameter in angstrom | above 0 |
  | `eps_k` | `double` | K | energy ratio ε/k in K | above 0 |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The viscosity in Pa s. It goes to `*out` (unit: Pa s).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_chapman_enskog_viscosity(78.0, 4.0, 300.0, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("chapman_enskog_viscosity = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_chapman_enskog_viscosity_f32(78.0F, 4.0F, 300.0F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("chapman_enskog_viscosity_f32 = %.6g\n", (double)result_f32);
}
```

```text
chapman_enskog_viscosity = 1.87005853201815e-05
chapman_enskog_viscosity_f32 = 1.87006e-05
```

- **Method:** The Chapman-Enskog equation with the collision integral of Neufeld.

### `sato_riedel_conductivity`

- **In plain words:** Estimates how well a liquid carries heat. You need its critical and boiling temperatures.
- **Call:**

  ```c
  int32_t rm_chemprops_sato_riedel_conductivity(double tc, double tb, double mw, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_sato_riedel_conductivity_f32(float tc, float tb, float mw, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tc` | `double` | K | critical temperature in K | above 0 |
  | `tb` | `double` | K | normal boiling point in K | above 0, below `tc` |
  | `mw` | `double` | g/mol | molar mass in g/mol | above 0 |
  | `t` | `double` | K | temperature in K | above 0, not above `tc` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The thermal conductivity in W/(m K). It goes to `*out` (unit: W/(m K)).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, an input is 0 or less, `tb` is not below `tc`, `t` is above `tc`, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_sato_riedel_conductivity(600.0, 400.0, 78.0, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("sato_riedel_conductivity = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_sato_riedel_conductivity_f32(600.0F, 400.0F, 78.0F, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("sato_riedel_conductivity_f32 = %.6g\n", (double)result_f32);
}
```

```text
sato_riedel_conductivity = 0.141047818761944
sato_riedel_conductivity_f32 = 0.141048
```

- **Method:** The Sato-Riedel correlation.

### `eucken_conductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
- **Call:**

  ```c
  int32_t rm_chemprops_eucken_conductivity(double mw, double cv, double eta, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_eucken_conductivity_f32(float mw, float cv, float eta, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | `double` | g/mol | molar mass in g/mol | above 0 |
  | `cv` | `double` | none | heat capacity at constant volume in J/ | above 0 |
  | `eta` | `double` | Pa s | viscosity in Pa s | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The thermal conductivity in W/(m K). It goes to `*out` (unit: W/(m K)).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_eucken_conductivity(30.0, 20.0, 1e-05, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("eucken_conductivity = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_eucken_conductivity_f32(30.0F, 20.0F, 1e-05F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("eucken_conductivity_f32 = %.6g\n", (double)result_f32);
}
```

```text
eucken_conductivity = 0.0129025136302816
eucken_conductivity_f32 = 0.0129025
```

- **Method:** The Eucken relation, `k = eta (cv + 2.25 R) / M`.

### `eucken_modified_conductivity`

- **In plain words:** Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.
- **Call:**

  ```c
  int32_t rm_chemprops_eucken_modified_conductivity(double mw, double cv, double eta, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_eucken_modified_conductivity_f32(float mw, float cv, float eta, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | `double` | g/mol | molar mass in g/mol | above 0 |
  | `cv` | `double` | none | heat capacity at constant volume in J/ | above 0 |
  | `eta` | `double` | Pa s | viscosity in Pa s | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The thermal conductivity in W/(m K). It goes to `*out` (unit: W/(m K)).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, an input is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_eucken_modified_conductivity(30.0, 20.0, 1e-05, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("eucken_modified_conductivity = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_eucken_modified_conductivity_f32(30.0F, 20.0F, 1e-05F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("eucken_modified_conductivity_f32 = %.6g\n", (double)result_f32);
}
```

```text
eucken_modified_conductivity = 0.0137055329447104
eucken_modified_conductivity_f32 = 0.0137055
```

- **Method:** The modified Eucken relation, `k = eta (1.32 cv + 1.77 R) / M`.

### `group_sum`

- **In plain words:** Adds up the parts of a molecule. For each kind of group you give the count and the amount that one group adds.
- **Call:**

  ```c
  int32_t rm_chemprops_group_sum(const double *counts, size_t counts_len, const double *values, size_t values_len, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_group_sum_f32(const float *counts, size_t counts_len, const float *values, size_t values_len, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `counts` | `const double *` | none | how many groups of each kind | not null; finite, not below 0; fractions are allowed |
  | `counts_len` | `size_t` | count | Length of `counts`, in elements | must match the real length of `counts` |
  | `values` | `const double *` | none | the amount of each kind | not null; finite; the same length as `counts` |
  | `values_len` | `size_t` | count | Length of `values`, in elements | must match the real length of `values` |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The sum of each count times its amount. An empty list gives 0. It goes to `*out` (unit: caller contribution units).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A count is not finite or is below 0, the lists differ in length, a value is not finite, or the sum does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double counts[2] = {1.0, 2.0};
const double values[2] = {10.0, 20.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_group_sum(counts, 2, values, 2, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("group_sum = %.15g\n", result);
}

const float counts_f32[2] = {1.0F, 2.0F};
const float values_f32[2] = {10.0F, 20.0F};
float result_f32 = 0.0F;
if (rm_chemprops_group_sum_f32(counts_f32, 2, values_f32, 2, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("group_sum_f32 = %.6g\n", (double)result_f32);
}
```

```text
group_sum = 50
group_sum_f32 = 50
```

- **Method:** The sum of `counts[k] * values[k]`, added in order.

### `joback_tb`

- **In plain words:** Estimates the normal boiling point of a chemical from the groups in its molecule.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_tb(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_tb_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the Joback group sum for boiling point | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The normal boiling point in K. It goes to `*out` (unit: K).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite, or the result is below 0 or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_joback_tb(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_tb = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_joback_tb_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_tb_f32 = %.6g\n", (double)result_f32);
}
```

```text
joback_tb = 298
joback_tb_f32 = 298
```

- **Method:** Joback: `198 + sum`.

### `joback_tm`

- **In plain words:** Estimates the melting point of a chemical from the groups in its molecule.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_tm(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_tm_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the Joback group sum for melting point | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The melting point in K. It goes to `*out` (unit: K).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite, or the result is below 0 or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_joback_tm(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_tm = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_joback_tm_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_tm_f32 = %.6g\n", (double)result_f32);
}
```

```text
joback_tm = 222.5
joback_tm_f32 = 222.5
```

- **Method:** Joback: `122.5 + sum`.

### `joback_tc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_tc(double tb, double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_tc_f32(float tb, float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tb` | `double` | K | normal boiling point in K | above 0 |
  | `sum` | `double` | none | the Joback group sum for critical temperature | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The critical temperature in K. It goes to `*out` (unit: K).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `tb` or `sum` is not finite, `tb` is 0 or less, or the result is below 0 or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_joback_tc(400.0, 0.8, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_tc = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_joback_tc_f32(400.0F, 0.8F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_tc_f32 = %.6g\n", (double)result_f32);
}
```

```text
joback_tc = 558.659217877095
joback_tc_f32 = 558.659
```

- **Method:** Joback: `tb / (0.584 + 0.965 sum - sum²)`.

### `joback_pc`

- **In plain words:** Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_pc(double atoms, double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_pc_f32(float atoms, float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `atoms` | `double` | none | the number of atoms in the molecule | finite, above 0 |
  | `sum` | `double` | none | the Joback group sum for critical pressure | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The critical pressure in Pa. It goes to `*out` (unit: Pa).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `atoms` or `sum` is not finite, `atoms` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_joback_pc(10.0, 0.5, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_pc = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_joback_pc_f32(10.0F, 0.5F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_pc_f32 = %.6g\n", (double)result_f32);
}
```

```text
joback_pc = 793493.354493156
joback_pc_f32 = 793493
```

- **Method:** Joback: `1e5 / (0.113 + 0.0032 atoms - sum)²`.

### `joback_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_vc(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_vc_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the Joback group sum for critical volume | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The critical volume in m³/mol. It goes to `*out` (unit: m^3/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite, or the result is below 0 or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_joback_vc(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_vc = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_joback_vc_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_vc_f32 = %.6g\n", (double)result_f32);
}
```

```text
joback_vc = 0.0001175
joback_vc_f32 = 0.0001175
```

- **Method:** Joback: `(17.5 + sum) * 1e-6`.

### `joback_hf`

- **In plain words:** Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_hf(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_hf_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the Joback group sum for enthalpy of formation | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The enthalpy of formation in J/mol. It can be negative. It goes to `*out` (unit: J/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_joback_hf(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_hf = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_joback_hf_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_hf_f32 = %.6g\n", (double)result_f32);
}
```

```text
joback_hf = 168290
joback_hf_f32 = 168290
```

- **Method:** Joback: `(68.29 + sum) * 1e3`.

### `joback_gf`

- **In plain words:** Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_gf(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_gf_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the Joback group sum for Gibbs energy | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The Gibbs energy of formation in J/mol. It can be negative. It goes to `*out` (unit: J/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_joback_gf(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_gf = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_joback_gf_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_gf_f32 = %.6g\n", (double)result_f32);
}
```

```text
joback_gf = 153880
joback_gf_f32 = 153880
```

- **Method:** Joback: `(53.88 + sum) * 1e3`.

### `joback_hvap`

- **In plain words:** Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_hvap(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_hvap_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the Joback group sum for enthalpy of vaporization | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The enthalpy of vaporization in J/mol. It goes to `*out` (unit: J/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite, or the result is below 0 or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_joback_hvap(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_hvap = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_joback_hvap_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_hvap_f32 = %.6g\n", (double)result_f32);
}
```

```text
joback_hvap = 115300
joback_hvap_f32 = 115300
```

- **Method:** Joback: `(15.30 + sum) * 1e3`.

### `joback_hfus`

- **In plain words:** Estimates the heat that melts one mole of a solid at its melting point.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_hfus(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_hfus_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the Joback group sum for enthalpy of fusion | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The enthalpy of fusion in J/mol. It goes to `*out` (unit: J/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_joback_hfus(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_hfus = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_joback_hfus_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_hfus_f32 = %.6g\n", (double)result_f32);
}
```

```text
joback_hfus = 99120
joback_hfus_f32 = 99120
```

- **Method:** Joback: `(-0.88 + sum) * 1e3`.

### `joback_cp`

- **In plain words:** Estimates the heat capacity of an ideal gas at a given temperature from the groups in its molecule.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_cp(const double *sums, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_cp_f32(const float *sums, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sums` | `const double *` | none | four Joback group sums for the heat-capacity terms | exactly 4 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The heat capacity in J/(mol K). It goes to `*out` (unit: J/(mol K)).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: A sum or `t` is not finite, `t` is 0 or less, or the result does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double sums[4] = {30.0, -0.1, 0.0005, -1e-07};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_joback_cp(sums, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_cp = %.15g\n", result);
}

const float sums_f32[4] = {30.0F, -0.1F, 0.0005F, -1e-07F};
float result_f32 = 0.0F;
if (rm_chemprops_joback_cp_f32(sums_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_cp_f32 = %.6g\n", (double)result_f32);
}
```

```text
joback_cp = 48.46725
joback_cp_f32 = 48.4673
```

- **Method:** Joback: a polynomial of the third degree in the temperature.

### `joback_viscosity`

- **In plain words:** Estimates the viscosity of a liquid at a given temperature from the groups in its molecule.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_viscosity(double mw, const double *sums, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_viscosity_f32(float mw, const float *sums, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | `double` | g/mol | molar mass in g/mol | above 0 |
  | `sums` | `const double *` | none | two Joback group sums for viscosity | exactly 2 readable elements; not null; finite |
  | `t` | `double` | K | temperature in K | above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The viscosity in Pa s. It goes to `*out` (unit: Pa s).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, `mw` or `t` is 0 or less, or the result is below 0 or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const double sums[2] = {700.0, 5.0};
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_joback_viscosity(78.0, sums, 350.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_viscosity = %.15g\n", result);
}

const float sums_f32[2] = {700.0F, 5.0F};
float result_f32 = 0.0F;
if (rm_chemprops_joback_viscosity_f32(78.0F, sums_f32, 350.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("joback_viscosity_f32 = %.6g\n", (double)result_f32);
}
```

```text
joback_viscosity = 0.211538488957128
joback_viscosity_f32 = 0.211538
```

- **Method:** Joback: `mw * exp((s0 - 597.82) / t + s1 - 11.202)`.

### `lydersen_tc`

- **In plain words:** Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_lydersen_tc(double tb, double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lydersen_tc_f32(float tb, float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `tb` | `double` | K | normal boiling point in K | above 0 |
  | `sum` | `double` | none | the Lydersen group sum | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The critical temperature in K. It goes to `*out` (unit: K).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, `tb` is 0 or less, or the result is 0 or less or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_lydersen_tc(400.0, 0.1, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("lydersen_tc = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_lydersen_tc_f32(400.0F, 0.1F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("lydersen_tc_f32 = %.6g\n", (double)result_f32);
}
```

```text
lydersen_tc = 608.82800608828
lydersen_tc_f32 = 608.828
```

- **Method:** Lydersen: `tb / (0.567 + sum - sum²)`.

### `lydersen_pc`

- **In plain words:** Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_lydersen_pc(double mw, double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lydersen_pc_f32(float mw, float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `mw` | `double` | g/mol | molar mass in g/mol | above 0 |
  | `sum` | `double` | none | the Lydersen group sum | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The critical pressure in Pa. It goes to `*out` (unit: Pa).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: An input is not finite, `mw` is 0 or less, or the result is 0 or less or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_lydersen_pc(78.0, 1.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("lydersen_pc = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_lydersen_pc_f32(78.0F, 1.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("lydersen_pc_f32 = %.6g\n", (double)result_f32);
}
```

```text
lydersen_pc = 4401509.24482067
lydersen_pc_f32 = 4.40151e+06
```

- **Method:** Lydersen: `101325 mw / (0.34 + sum)²`.

### `lydersen_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point.
- **Call:**

  ```c
  int32_t rm_chemprops_lydersen_vc(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lydersen_vc_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the Lydersen group sum | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The critical volume in m³/mol. It goes to `*out` (unit: m^3/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_lydersen_vc(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("lydersen_vc = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_lydersen_vc_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("lydersen_vc_f32 = %.6g\n", (double)result_f32);
}
```

```text
lydersen_vc = 0.00014
lydersen_vc_f32 = 0.00014
```

- **Method:** Lydersen: `(40 + sum) * 1e-6`.

### `cg_tc`

- **In plain words:** Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_tc(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_tc_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the group sum | finite, above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The critical temperature in K. It goes to `*out` (unit: K).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_cg_tc(10.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_tc = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_cg_tc_f32(10.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_tc_f32 = %.6g\n", (double)result_f32);
}
```

```text
cg_tc = 417.062632723826
cg_tc_f32 = 417.063
```

- **Method:** Constantinou-Gani: `181.128 ln(sum)`.

### `cg_pc`

- **In plain words:** Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_pc(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_pc_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the group sum | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The critical pressure in Pa. It goes to `*out` (unit: Pa).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_cg_pc(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_pc = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_cg_pc_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_pc_f32 = %.6g\n", (double)result_f32);
}
```

```text
cg_pc = 137059.979986092
cg_pc_f32 = 137060
```

- **Method:** Constantinou-Gani: `(1 / (sum + 0.10022)² + 1.3705) * 1e5`.

### `cg_vc`

- **In plain words:** Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_vc(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_vc_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the group sum | finite |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The critical volume in m³/mol. It goes to `*out` (unit: m^3/mol).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite, or the result is 0 or less or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_cg_vc(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_vc = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_cg_vc_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_vc_f32 = %.6g\n", (double)result_f32);
}
```

```text
cg_vc = 0.09999565
cg_vc_f32 = 0.0999957
```

- **Method:** Constantinou-Gani: `(sum - 0.00435) * 1e-3`.

### `cg_tb`

- **In plain words:** Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_tb(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_tb_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the group sum | finite, above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The normal boiling point in K. It goes to `*out` (unit: K).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_cg_tb(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_tb = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_cg_tb_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_tb_f32 = %.6g\n", (double)result_f32);
}
```

```text
cg_tb = 941.10797403834
cg_tb_f32 = 941.108
```

- **Method:** Constantinou-Gani: `204.359 ln(sum)`.

### `cg_tm`

- **In plain words:** Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_tm(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_tm_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the group sum | finite, above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The melting point in K. It goes to `*out` (unit: K).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_cg_tm(100.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_tm = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_cg_tm_f32(100.0F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_tm_f32 = %.6g\n", (double)result_f32);
}
```

```text
cg_tm = 471.68455629983
cg_tm_f32 = 471.685
```

- **Method:** Constantinou-Gani: `102.425 ln(sum)`.

### `cg_omega`

- **In plain words:** Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_omega(double sum, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_omega_f32(float sum, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sum` | `double` | none | the group sum | finite, above 0 |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The acentric factor. It has no unit. It goes to `*out` (unit: dimensionless).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `sum` is not finite or is 0 or less, or the result is 0 or less or does not fit in the number type. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
RmChempropsErrorDetail detail = {0};
double result = 0.0;
if (rm_chemprops_cg_omega(0.5, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_omega = %.15g\n", result);
}

float result_f32 = 0.0F;
if (rm_chemprops_cg_omega_f32(0.5F, &result_f32, &detail) == RM_CHEMPROPS_OK) {
    printf("cg_omega_f32 = %.6g\n", (double)result_f32);
}
```

```text
cg_omega = 0.104028802744441
cg_omega_f32 = 0.104029
```

- **Method:** Constantinou-Gani: `0.4085 ln(sum + 1.1507)^(1 / 0.5050)`.

### `parse_record`

- **In plain words:** Reads one line of text with the coefficients of one chemical and one property. Use it to load your own data file line by line.
- **Call:**

  ```c
  int32_t rm_chemprops_parse_record(const char *line, size_t line_len, RmChempropsRecord *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_parse_record_f32(const char *line, size_t line_len, RmChempropsRecord *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `line` | `const char *` | none | text with 8 fields separated by `;`: name, InChIKey, PubChem CID, property, form, `tmin`, `tmax` and the coefficients. InChIKey and CID may be empty. `tmin` must be above 0 and `tmax` above `tmin` | not null; none stated |
  | `line_len` | `size_t` | count | Length of `line`, in bytes | must match the real length of `line` |
  | `out` | `RmChempropsRecord *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. A record, or nothing for an empty line or a line that starts with `#`. It goes to `*out` (unit: see below).
  `RmChempropsRecord` has these fields: `present` (`int32_t`, 1 for a record, 0 for a blank or comment line), `form` (`int32_t`, form code 0 to 11), `count` (`uint64_t`, number of coefficients), `tmin` and `tmax` (`double`, in K), and `coefficients` (`double[8]`).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: The line has not 8 fields, the name, InChIKey or CID is not valid, the form is not known, `tmin` or `tmax` is not a valid number in order, or the count of the coefficients is wrong for the form or one of them is not a finite number. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const char *line = "example;;;cp;dippr100;200;400;2 0.5 0 0 0";
RmChempropsRecord record;
RmChempropsErrorDetail detail = {0};
if (rm_chemprops_parse_record(line, strlen(line), &record, &detail) == RM_CHEMPROPS_OK) {
    printf("present = %d, form = %d, count = %d\n", (int)record.present,
           (int)record.form, (int)record.count);
}
```

```text
present = 1, form = 3, count = 5
```

- **Method:** The function splits the line, checks each field in order and keeps the coefficients in the record.

### `record_eval`

- **In plain words:** Works out the property of a record at a temperature. It picks the right equation from the form of the record.
- **Call:**

  ```c
  int32_t rm_chemprops_record_eval(const RmChempropsRecord *record, double t, double *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_record_eval_f32(const RmChempropsRecord *record, float t, float *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `record` | `const RmChempropsRecord *` | none | a record from `parse_record` | not null; none stated |
  | `t` | `double` | K | temperature in K | above 0, from `tmin` to `tmax` of the record |
  | `out` | `double *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The property, in the unit of the coefficients of the record. It goes to `*out` (unit: the unit of the record form).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: `t` is not finite, is 0 or less or is outside the range of the record, or the equation of the form fails. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const char *line = "example;;;cp;dippr100;200;400;2 0.5 0 0 0";
RmChempropsRecord record;
double result = 0.0;
RmChempropsErrorDetail detail = {0};
if (rm_chemprops_parse_record(line, strlen(line), &record, &detail) == RM_CHEMPROPS_OK
    && rm_chemprops_record_eval(&record, 300.0, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("record_eval = %.15g\n", result);
}
```

```text
record_eval = 152
```

- **Method:** The function calls the function of the form of the record (Antoine, Wagner, DIPPR, NASA 7 or Shomate).

### `is_inchikey`

- **In plain words:** Tells you if a text has the form of an InChIKey. Use it to catch a typing mistake before you look up a chemical.
- **Call:**

  ```c
  int32_t rm_chemprops_is_inchikey(const char *key, size_t key_len, int32_t *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_is_inchikey_f32(const char *key, size_t key_len, int32_t *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end.
- **Inputs:** all pointers must be readable, aligned and not null. The call writes `out` only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `key` | `const char *` | none | the text to check | not null; none stated |
  | `key_len` | `size_t` | count | Length of `key`, in bytes | must match the real length of `key` |
  | `out` | `int32_t *` | see Result | Receives the result | not null; may not overlap an input |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. True when the text has the form of an InChIKey, false when it has not. It does not check that the chemical exists. It goes to `*out` (unit: see below).
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`: pass a real pointer. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when this happens: It never fails. It gives false for a text of the wrong form. Read `detail.field` and `detail.reason`, and the position in the status code, to find the input to correct.
- **Example:**

<!-- example -->

```c
const char *key = "ABCDEFGHIJKLMN-OPQRSTUVSA-N";
int32_t result = 0;
RmChempropsErrorDetail detail = {0};
if (rm_chemprops_is_inchikey(key, strlen(key), &result, &detail) == RM_CHEMPROPS_OK) {
    printf("is_inchikey = %d\n", (int)result);
}
```

```text
is_inchikey = 1
```

- **Method:** The function checks the length and the character classes of the three parts of the key.

#### Helpers

- `int32_t rm_chemprops_error_kind(int32_t code);` returns the kind of a status code (`code & 255`).
- `const char *rm_chemprops_error_kind_name(int32_t code);` returns the name of the kind, such as `invalid_input`. The text is static: do not change it and do not free it.
- `const char *rm_chemprops_version(void);` returns the library version as a static text.

### `cg_tc_u`

- **In plain words:** The uncertainty form of `cg_tc`. Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_tc_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_tc_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_tc`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_cg_tc_u((rm_measured){2.0, 0.02}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_tc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `cg_tc_propagate`

- **In plain words:** The uncertainty form of `cg_tc`. Estimates the critical temperature of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_tc_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_tc_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_tc`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {2.0};
double u[] = {0.02};
double gradient[1];
if (rm_chemprops_cg_tc_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_tc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `cg_pc_u`

- **In plain words:** The uncertainty form of `cg_pc`. Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_pc_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_pc_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_pc`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_cg_pc_u((rm_measured){1.0, 0.01}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_pc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `cg_pc_propagate`

- **In plain words:** The uncertainty form of `cg_pc`. Estimates the critical pressure of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_pc_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_pc_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_pc`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {1.0};
double u[] = {0.01};
double gradient[1];
if (rm_chemprops_cg_pc_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_pc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `cg_vc_u`

- **In plain words:** The uncertainty form of `cg_vc`. Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_vc_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_vc_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_vc`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_cg_vc_u((rm_measured){0.3, 0.003}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_vc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `cg_vc_propagate`

- **In plain words:** The uncertainty form of `cg_vc`. Estimates the volume of one mole of a chemical at its critical point, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_vc_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_vc_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_vc`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {0.3};
double u[] = {0.003};
double gradient[1];
if (rm_chemprops_cg_vc_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_vc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `cg_tb_u`

- **In plain words:** The uncertainty form of `cg_tb`. Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_tb_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_tb_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_tb`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_cg_tb_u((rm_measured){2.0, 0.02}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_tb`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `cg_tb_propagate`

- **In plain words:** The uncertainty form of `cg_tb`. Estimates the normal boiling point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_tb_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_tb_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_tb`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {2.0};
double u[] = {0.02};
double gradient[1];
if (rm_chemprops_cg_tb_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_tb`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `cg_tm_u`

- **In plain words:** The uncertainty form of `cg_tm`. Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_tm_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_tm_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_tm`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_cg_tm_u((rm_measured){2.0, 0.02}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_tm`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `cg_tm_propagate`

- **In plain words:** The uncertainty form of `cg_tm`. Estimates the melting point of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_tm_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_tm_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_tm`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {2.0};
double u[] = {0.02};
double gradient[1];
if (rm_chemprops_cg_tm_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_tm`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `cg_omega_u`

- **In plain words:** The uncertainty form of `cg_omega`. Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_omega_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_omega_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_omega`. Result in dimensionless. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_cg_omega_u((rm_measured){0.5, 0.005}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_omega`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `cg_omega_propagate`

- **In plain words:** The uncertainty form of `cg_omega`. Estimates the acentric factor of a chemical from its groups, by the Constantinou-Gani method.
- **Call:**

  ```c
  int32_t rm_chemprops_cg_omega_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_cg_omega_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_cg_omega`. Result in dimensionless. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {0.5};
double u[] = {0.005};
double gradient[1];
if (rm_chemprops_cg_omega_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `cg_omega`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `rackett_volume_u`

- **In plain words:** The uncertainty form of `rackett_volume`. Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.
- **Call:**

  ```c
  int32_t rm_chemprops_rackett_volume_u(rm_measured tc, rm_measured pc, rm_measured zra, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_rackett_volume_u_f32(rm_measured_f32 tc, rm_measured_f32 pc, rm_measured_f32 zra, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_rackett_volume`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_rackett_volume_u((rm_measured){500.0, 5}, (rm_measured){4.0e6, 4e+04}, (rm_measured){0.27, 0.0027}, (rm_measured){300.0, 3}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `rackett_volume`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `rackett_volume_propagate`

- **In plain words:** The uncertainty form of `rackett_volume`. Tells you the volume of one mole of a liquid at a given temperature. You need the critical point and the Rackett factor of the liquid.
- **Call:**

  ```c
  int32_t rm_chemprops_rackett_volume_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_rackett_volume_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_rackett_volume`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {500.0, 4.0e6, 0.27, 300.0};
double u[] = {5, 4e+04, 0.0027, 3};
double gradient[4];
if (rm_chemprops_rackett_volume_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `rackett_volume`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `rackett_volume_ref_u`

- **In plain words:** The uncertainty form of `rackett_volume_ref`. Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_rackett_volume_ref_u(rm_measured tc, rm_measured zra, rm_measured t_ref, rm_measured v_ref, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_rackett_volume_ref_u_f32(rm_measured_f32 tc, rm_measured_f32 zra, rm_measured_f32 t_ref, rm_measured_f32 v_ref, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_rackett_volume_ref`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_rackett_volume_ref_u((rm_measured){500.0, 5}, (rm_measured){0.27, 0.0027}, (rm_measured){290.0, 2.9}, (rm_measured){1.0e-4, 1e-06}, (rm_measured){350.0, 3.5}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `rackett_volume_ref`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `rackett_volume_ref_propagate`

- **In plain words:** The uncertainty form of `rackett_volume_ref`. Tells you the volume of one mole of a liquid at a new temperature. You know its volume at one other temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_rackett_volume_ref_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_rackett_volume_ref_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_rackett_volume_ref`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {500.0, 0.27, 290.0, 1.0e-4, 350.0};
double u[] = {5, 0.0027, 2.9, 1e-06, 3.5};
double gradient[5];
if (rm_chemprops_rackett_volume_ref_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `rackett_volume_ref`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `costald_volume_u`

- **In plain words:** The uncertainty form of `costald_volume`. Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.
- **Call:**

  ```c
  int32_t rm_chemprops_costald_volume_u(rm_measured tc, rm_measured v_star, rm_measured omega, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_costald_volume_u_f32(rm_measured_f32 tc, rm_measured_f32 v_star, rm_measured_f32 omega, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_costald_volume`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_costald_volume_u((rm_measured){500.0, 5}, (rm_measured){1.0e-4, 1e-06}, (rm_measured){0.3, 0.003}, (rm_measured){300.0, 3}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `costald_volume`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `costald_volume_propagate`

- **In plain words:** The uncertainty form of `costald_volume`. Tells you the volume of one mole of a liquid at a given temperature. Use it when you have the COSTALD characteristic volume and the acentric factor.
- **Call:**

  ```c
  int32_t rm_chemprops_costald_volume_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_costald_volume_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_costald_volume`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {500.0, 1.0e-4, 0.3, 300.0};
double u[] = {5, 1e-06, 0.003, 3};
double gradient[4];
if (rm_chemprops_costald_volume_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `costald_volume`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_tb_u`

- **In plain words:** The uncertainty form of `joback_tb`. Estimates the normal boiling point of a chemical from the groups in its molecule.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_tb_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_tb_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_tb`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_joback_tb_u((rm_measured){100.0, 1}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_tb`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_tb_propagate`

- **In plain words:** The uncertainty form of `joback_tb`. Estimates the normal boiling point of a chemical from the groups in its molecule.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_tb_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_tb_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_tb`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {100.0};
double u[] = {1};
double gradient[1];
if (rm_chemprops_joback_tb_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_tb`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_tm_u`

- **In plain words:** The uncertainty form of `joback_tm`. Estimates the melting point of a chemical from the groups in its molecule.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_tm_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_tm_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_tm`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_joback_tm_u((rm_measured){100.0, 1}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_tm`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_tm_propagate`

- **In plain words:** The uncertainty form of `joback_tm`. Estimates the melting point of a chemical from the groups in its molecule.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_tm_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_tm_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_tm`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {100.0};
double u[] = {1};
double gradient[1];
if (rm_chemprops_joback_tm_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_tm`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_tc_u`

- **In plain words:** The uncertainty form of `joback_tc`. Estimates the critical temperature of a chemical. You need its boiling point and its group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_tc_u(rm_measured tb, rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_tc_u_f32(rm_measured_f32 tb, rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_tc`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_joback_tc_u((rm_measured){400.0, 4}, (rm_measured){0.2, 0.002}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_tc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_tc_propagate`

- **In plain words:** The uncertainty form of `joback_tc`. Estimates the critical temperature of a chemical. You need its boiling point and its group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_tc_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_tc_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_tc`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {400.0, 0.2};
double u[] = {4, 0.002};
double gradient[2];
if (rm_chemprops_joback_tc_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_tc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_pc_u`

- **In plain words:** The uncertainty form of `joback_pc`. Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_pc_u(rm_measured atoms, rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_pc_u_f32(rm_measured_f32 atoms, rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_pc`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_joback_pc_u((rm_measured){30.0, 0.3}, (rm_measured){0.1, 0.001}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_pc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_pc_propagate`

- **In plain words:** The uncertainty form of `joback_pc`. Estimates the critical pressure of a chemical. You need the number of atoms in a molecule and its group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_pc_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_pc_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_pc`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {30.0, 0.1};
double u[] = {0.3, 0.001};
double gradient[2];
if (rm_chemprops_joback_pc_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_pc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_vc_u`

- **In plain words:** The uncertainty form of `joback_vc`. Estimates the volume of one mole of a chemical at its critical point.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_vc_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_vc_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_vc`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_joback_vc_u((rm_measured){10.0, 0.1}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_vc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_vc_propagate`

- **In plain words:** The uncertainty form of `joback_vc`. Estimates the volume of one mole of a chemical at its critical point.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_vc_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_vc_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_vc`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {10.0};
double u[] = {0.1};
double gradient[1];
if (rm_chemprops_joback_vc_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_vc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_hf_u`

- **In plain words:** The uncertainty form of `joback_hf`. Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_hf_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_hf_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_hf`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_joback_hf_u((rm_measured){10.0, 0.1}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_hf`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_hf_propagate`

- **In plain words:** The uncertainty form of `joback_hf`. Estimates the heat that is set free or taken in when one mole of an ideal gas forms from its elements.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_hf_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_hf_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_hf`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {10.0};
double u[] = {0.1};
double gradient[1];
if (rm_chemprops_joback_hf_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_hf`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_gf_u`

- **In plain words:** The uncertainty form of `joback_gf`. Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_gf_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_gf_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_gf`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_joback_gf_u((rm_measured){10.0, 0.1}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_gf`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_gf_propagate`

- **In plain words:** The uncertainty form of `joback_gf`. Estimates the Gibbs energy of formation of an ideal gas. It tells you if a chemical forms on its own from its elements.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_gf_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_gf_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_gf`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {10.0};
double u[] = {0.1};
double gradient[1];
if (rm_chemprops_joback_gf_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_gf`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_hvap_u`

- **In plain words:** The uncertainty form of `joback_hvap`. Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_hvap_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_hvap_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_hvap`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_joback_hvap_u((rm_measured){10.0, 0.1}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_hvap`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_hvap_propagate`

- **In plain words:** The uncertainty form of `joback_hvap`. Estimates the heat that turns one mole of liquid into gas at the normal boiling point.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_hvap_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_hvap_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_hvap`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {10.0};
double u[] = {0.1};
double gradient[1];
if (rm_chemprops_joback_hvap_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_hvap`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_hfus_u`

- **In plain words:** The uncertainty form of `joback_hfus`. Estimates the heat that melts one mole of a solid at its melting point.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_hfus_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_hfus_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_hfus`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_joback_hfus_u((rm_measured){10.0, 0.1}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_hfus`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `joback_hfus_propagate`

- **In plain words:** The uncertainty form of `joback_hfus`. Estimates the heat that melts one mole of a solid at its melting point.
- **Call:**

  ```c
  int32_t rm_chemprops_joback_hfus_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_joback_hfus_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_joback_hfus`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {10.0};
double u[] = {0.1};
double gradient[1];
if (rm_chemprops_joback_hfus_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `joback_hfus`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lydersen_tc_u`

- **In plain words:** The uncertainty form of `lydersen_tc`. Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_lydersen_tc_u(rm_measured tb, rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lydersen_tc_u_f32(rm_measured_f32 tb, rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lydersen_tc`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_lydersen_tc_u((rm_measured){300.0, 3}, (rm_measured){0.25, 0.0025}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lydersen_tc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lydersen_tc_propagate`

- **In plain words:** The uncertainty form of `lydersen_tc`. Estimates the critical temperature of a chemical. You need its boiling point and its Lydersen group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_lydersen_tc_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lydersen_tc_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lydersen_tc`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {300.0, 0.25};
double u[] = {3, 0.0025};
double gradient[2];
if (rm_chemprops_lydersen_tc_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lydersen_tc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lydersen_pc_u`

- **In plain words:** The uncertainty form of `lydersen_pc`. Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_lydersen_pc_u(rm_measured mw, rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lydersen_pc_u_f32(rm_measured_f32 mw, rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lydersen_pc`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_lydersen_pc_u((rm_measured){100.0, 1}, (rm_measured){0.2, 0.002}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lydersen_pc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lydersen_pc_propagate`

- **In plain words:** The uncertainty form of `lydersen_pc`. Estimates the critical pressure of a chemical. You need its molar mass and its Lydersen group sum.
- **Call:**

  ```c
  int32_t rm_chemprops_lydersen_pc_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lydersen_pc_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lydersen_pc`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {100.0, 0.2};
double u[] = {1, 0.002};
double gradient[2];
if (rm_chemprops_lydersen_pc_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lydersen_pc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lydersen_vc_u`

- **In plain words:** The uncertainty form of `lydersen_vc`. Estimates the volume of one mole of a chemical at its critical point.
- **Call:**

  ```c
  int32_t rm_chemprops_lydersen_vc_u(rm_measured sum, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lydersen_vc_u_f32(rm_measured_f32 sum, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lydersen_vc`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_lydersen_vc_u((rm_measured){0.2, 0.002}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lydersen_vc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lydersen_vc_propagate`

- **In plain words:** The uncertainty form of `lydersen_vc`. Estimates the volume of one mole of a chemical at its critical point.
- **Call:**

  ```c
  int32_t rm_chemprops_lydersen_vc_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lydersen_vc_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lydersen_vc`. Result in m^3/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {0.2};
double u[] = {0.002};
double gradient[1];
if (rm_chemprops_lydersen_vc_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lydersen_vc`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `letsou_stiel_viscosity_u`

- **In plain words:** The uncertainty form of `letsou_stiel_viscosity`. Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.
- **Call:**

  ```c
  int32_t rm_chemprops_letsou_stiel_viscosity_u(rm_measured tc, rm_measured pc, rm_measured omega, rm_measured mw, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_letsou_stiel_viscosity_u_f32(rm_measured_f32 tc, rm_measured_f32 pc, rm_measured_f32 omega, rm_measured_f32 mw, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_letsou_stiel_viscosity`. Result in Pa s. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_letsou_stiel_viscosity_u((rm_measured){600.0, 6}, (rm_measured){3.0e6, 3e+04}, (rm_measured){0.3, 0.003}, (rm_measured){100.0, 1}, (rm_measured){350.0, 3.5}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `letsou_stiel_viscosity`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `letsou_stiel_viscosity_propagate`

- **In plain words:** The uncertainty form of `letsou_stiel_viscosity`. Estimates the viscosity of a liquid at a high temperature. Use it when you know the critical point and the acentric factor.
- **Call:**

  ```c
  int32_t rm_chemprops_letsou_stiel_viscosity_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_letsou_stiel_viscosity_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_letsou_stiel_viscosity`. Result in Pa s. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {600.0, 3.0e6, 0.3, 100.0, 350.0};
double u[] = {6, 3e+04, 0.003, 1, 3.5};
double gradient[5];
if (rm_chemprops_letsou_stiel_viscosity_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `letsou_stiel_viscosity`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `chapman_enskog_viscosity_u`

- **In plain words:** The uncertainty form of `chapman_enskog_viscosity`. Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.
- **Call:**

  ```c
  int32_t rm_chemprops_chapman_enskog_viscosity_u(rm_measured mw, rm_measured sigma, rm_measured eps_k, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_chapman_enskog_viscosity_u_f32(rm_measured_f32 mw, rm_measured_f32 sigma, rm_measured_f32 eps_k, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_chapman_enskog_viscosity`. Result in Pa s. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_chapman_enskog_viscosity_u((rm_measured){30.0, 0.3}, (rm_measured){4.0, 0.04}, (rm_measured){200.0, 2}, (rm_measured){400.0, 4}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `chapman_enskog_viscosity`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `chapman_enskog_viscosity_propagate`

- **In plain words:** The uncertainty form of `chapman_enskog_viscosity`. Estimates the viscosity of a dilute gas at a given temperature. You need the size and the stickiness of the molecule.
- **Call:**

  ```c
  int32_t rm_chemprops_chapman_enskog_viscosity_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_chapman_enskog_viscosity_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_chapman_enskog_viscosity`. Result in Pa s. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {30.0, 4.0, 200.0, 400.0};
double u[] = {0.3, 0.04, 2, 4};
double gradient[4];
if (rm_chemprops_chapman_enskog_viscosity_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `chapman_enskog_viscosity`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `sato_riedel_conductivity_u`

- **In plain words:** The uncertainty form of `sato_riedel_conductivity`. Estimates how well a liquid carries heat. You need its critical and boiling temperatures.
- **Call:**

  ```c
  int32_t rm_chemprops_sato_riedel_conductivity_u(rm_measured tc, rm_measured tb, rm_measured mw, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_sato_riedel_conductivity_u_f32(rm_measured_f32 tc, rm_measured_f32 tb, rm_measured_f32 mw, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_sato_riedel_conductivity`. Result in W/(m K). `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_sato_riedel_conductivity_u((rm_measured){600.0, 6}, (rm_measured){400.0, 4}, (rm_measured){100.0, 1}, (rm_measured){300.0, 3}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `sato_riedel_conductivity`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `sato_riedel_conductivity_propagate`

- **In plain words:** The uncertainty form of `sato_riedel_conductivity`. Estimates how well a liquid carries heat. You need its critical and boiling temperatures.
- **Call:**

  ```c
  int32_t rm_chemprops_sato_riedel_conductivity_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_sato_riedel_conductivity_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_sato_riedel_conductivity`. Result in W/(m K). `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {600.0, 400.0, 100.0, 300.0};
double u[] = {6, 4, 1, 3};
double gradient[4];
if (rm_chemprops_sato_riedel_conductivity_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `sato_riedel_conductivity`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `eucken_conductivity_u`

- **In plain words:** The uncertainty form of `eucken_conductivity`. Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
- **Call:**

  ```c
  int32_t rm_chemprops_eucken_conductivity_u(rm_measured mw, rm_measured cv, rm_measured eta, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_eucken_conductivity_u_f32(rm_measured_f32 mw, rm_measured_f32 cv, rm_measured_f32 eta, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_eucken_conductivity`. Result in W/(m K). `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_eucken_conductivity_u((rm_measured){44.0, 0.44}, (rm_measured){30.0, 0.3}, (rm_measured){1.0e-5, 1e-07}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `eucken_conductivity`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `eucken_conductivity_propagate`

- **In plain words:** The uncertainty form of `eucken_conductivity`. Estimates how well a dilute gas carries heat. You know its viscosity and its heat capacity.
- **Call:**

  ```c
  int32_t rm_chemprops_eucken_conductivity_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_eucken_conductivity_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_eucken_conductivity`. Result in W/(m K). `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {44.0, 30.0, 1.0e-5};
double u[] = {0.44, 0.3, 1e-07};
double gradient[3];
if (rm_chemprops_eucken_conductivity_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `eucken_conductivity`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `eucken_modified_conductivity_u`

- **In plain words:** The uncertainty form of `eucken_modified_conductivity`. Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.
- **Call:**

  ```c
  int32_t rm_chemprops_eucken_modified_conductivity_u(rm_measured mw, rm_measured cv, rm_measured eta, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_eucken_modified_conductivity_u_f32(rm_measured_f32 mw, rm_measured_f32 cv, rm_measured_f32 eta, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_eucken_modified_conductivity`. Result in W/(m K). `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_eucken_modified_conductivity_u((rm_measured){44.0, 0.44}, (rm_measured){30.0, 0.3}, (rm_measured){1.0e-5, 1e-07}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `eucken_modified_conductivity`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `eucken_modified_conductivity_propagate`

- **In plain words:** The uncertainty form of `eucken_modified_conductivity`. Estimates how well a dilute gas carries heat. It is a closer fit than `eucken_conductivity` for molecules with more than one atom.
- **Call:**

  ```c
  int32_t rm_chemprops_eucken_modified_conductivity_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_eucken_modified_conductivity_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_eucken_modified_conductivity`. Result in W/(m K). `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {44.0, 30.0, 1.0e-5};
double u[] = {0.44, 0.3, 1e-07};
double gradient[3];
if (rm_chemprops_eucken_modified_conductivity_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `eucken_modified_conductivity`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `antoine_pressure_u`

- **In plain words:** The uncertainty form of `antoine_pressure`. Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.
- **Call:**

  ```c
  int32_t rm_chemprops_antoine_pressure_u(rm_measured a, rm_measured b, rm_measured c, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_antoine_pressure_u_f32(rm_measured_f32 a, rm_measured_f32 b, rm_measured_f32 c, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_antoine_pressure`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_antoine_pressure_u((rm_measured){5.0, 0.05}, (rm_measured){1200.0, 12}, (rm_measured){-40.0, 0.4}, (rm_measured){350.0, 3.5}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `antoine_pressure`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `antoine_pressure_propagate`

- **In plain words:** The uncertainty form of `antoine_pressure`. Tells you the vapor pressure of a liquid at a given temperature. You need the three Antoine numbers of the liquid.
- **Call:**

  ```c
  int32_t rm_chemprops_antoine_pressure_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_antoine_pressure_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_antoine_pressure`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {5.0, 1200.0, -40.0, 350.0};
double u[] = {0.05, 12, 0.4, 3.5};
double gradient[4];
if (rm_chemprops_antoine_pressure_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `antoine_pressure`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `antoine_temperature_u`

- **In plain words:** The uncertainty form of `antoine_temperature`. Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.
- **Call:**

  ```c
  int32_t rm_chemprops_antoine_temperature_u(rm_measured a, rm_measured b, rm_measured c, rm_measured p, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_antoine_temperature_u_f32(rm_measured_f32 a, rm_measured_f32 b, rm_measured_f32 c, rm_measured_f32 p, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_antoine_temperature`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_antoine_temperature_u((rm_measured){5.0, 0.05}, (rm_measured){1200.0, 12}, (rm_measured){-40.0, 0.4}, (rm_measured){1.0e3, 10}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `antoine_temperature`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `antoine_temperature_propagate`

- **In plain words:** The uncertainty form of `antoine_temperature`. Tells you at which temperature a liquid has a given vapor pressure. It is the reverse of `antoine_pressure`. You need the same three Antoine numbers.
- **Call:**

  ```c
  int32_t rm_chemprops_antoine_temperature_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_antoine_temperature_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_antoine_temperature`. Result in K. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {5.0, 1200.0, -40.0, 1.0e3};
double u[] = {0.05, 12, 0.4, 10};
double gradient[4];
if (rm_chemprops_antoine_temperature_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `antoine_temperature`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lee_kesler_pressure_u`

- **In plain words:** The uncertainty form of `lee_kesler_pressure`. Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.
- **Call:**

  ```c
  int32_t rm_chemprops_lee_kesler_pressure_u(rm_measured tc, rm_measured pc, rm_measured omega, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lee_kesler_pressure_u_f32(rm_measured_f32 tc, rm_measured_f32 pc, rm_measured_f32 omega, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lee_kesler_pressure`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_lee_kesler_pressure_u((rm_measured){560.0, 5.6}, (rm_measured){4.5e6, 4.5e+04}, (rm_measured){0.35, 0.0035}, (rm_measured){300.0, 3}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lee_kesler_pressure`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lee_kesler_pressure_propagate`

- **In plain words:** The uncertainty form of `lee_kesler_pressure`. Gives a rough vapor pressure when you know only the critical point and the acentric factor. You need no fitted numbers.
- **Call:**

  ```c
  int32_t rm_chemprops_lee_kesler_pressure_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lee_kesler_pressure_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lee_kesler_pressure`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {560.0, 4.5e6, 0.35, 300.0};
double u[] = {5.6, 4.5e+04, 0.0035, 3};
double gradient[4];
if (rm_chemprops_lee_kesler_pressure_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lee_kesler_pressure`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `ambrose_walton_pressure_u`

- **In plain words:** The uncertainty form of `ambrose_walton_pressure`. Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.
- **Call:**

  ```c
  int32_t rm_chemprops_ambrose_walton_pressure_u(rm_measured tc, rm_measured pc, rm_measured omega, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_ambrose_walton_pressure_u_f32(rm_measured_f32 tc, rm_measured_f32 pc, rm_measured_f32 omega, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_ambrose_walton_pressure`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_ambrose_walton_pressure_u((rm_measured){560.0, 5.6}, (rm_measured){4.5e6, 4.5e+04}, (rm_measured){0.35, 0.0035}, (rm_measured){300.0, 3}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `ambrose_walton_pressure`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `ambrose_walton_pressure_propagate`

- **In plain words:** The uncertainty form of `ambrose_walton_pressure`. Gives a rough vapor pressure from the critical point and the acentric factor. It is another way to do what `lee_kesler_pressure` does.
- **Call:**

  ```c
  int32_t rm_chemprops_ambrose_walton_pressure_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_ambrose_walton_pressure_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_ambrose_walton_pressure`. Result in Pa. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {560.0, 4.5e6, 0.35, 300.0};
double u[] = {5.6, 4.5e+04, 0.0035, 3};
double gradient[4];
if (rm_chemprops_ambrose_walton_pressure_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `ambrose_walton_pressure`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `acentric_factor_u`

- **In plain words:** The uncertainty form of `acentric_factor`. Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_acentric_factor_u(rm_measured pc, rm_measured psat, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_acentric_factor_u_f32(rm_measured_f32 pc, rm_measured_f32 psat, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_acentric_factor`. Result dimensionless. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_acentric_factor_u((rm_measured){4.5e6, 4.5e+04}, (rm_measured){5.0e5, 5e+03}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `acentric_factor`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `acentric_factor_propagate`

- **In plain words:** The uncertainty form of `acentric_factor`. Tells you the acentric factor of a chemical. You need its critical pressure and its vapor pressure at 0.7 times its critical temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_acentric_factor_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_acentric_factor_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_acentric_factor`. Result dimensionless. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {4.5e6, 5.0e5};
double u[] = {4.5e+04, 5e+03};
double gradient[2];
if (rm_chemprops_acentric_factor_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `acentric_factor`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lee_kesler_acentric_u`

- **In plain words:** The uncertainty form of `lee_kesler_acentric`. Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_lee_kesler_acentric_u(rm_measured tc, rm_measured pc, rm_measured tb, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lee_kesler_acentric_u_f32(rm_measured_f32 tc, rm_measured_f32 pc, rm_measured_f32 tb, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lee_kesler_acentric`. Result dimensionless. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_lee_kesler_acentric_u((rm_measured){640.0, 6.4}, (rm_measured){3.2e6, 3.2e+04}, (rm_measured){400.0, 4}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lee_kesler_acentric`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lee_kesler_acentric_propagate`

- **In plain words:** The uncertainty form of `lee_kesler_acentric`. Estimates the acentric factor when you know the critical point and the normal boiling point. Use it when you have no vapor pressure at 0.7 times the critical temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_lee_kesler_acentric_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lee_kesler_acentric_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lee_kesler_acentric`. Result dimensionless. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {640.0, 3.2e6, 400.0};
double u[] = {6.4, 3.2e+04, 4};
double gradient[3];
if (rm_chemprops_lee_kesler_acentric_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lee_kesler_acentric`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `watson_enthalpy_u`

- **In plain words:** The uncertainty form of `watson_enthalpy`. Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_watson_enthalpy_u(rm_measured tc, rm_measured t_ref, rm_measured h_ref, rm_measured n, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_watson_enthalpy_u_f32(rm_measured_f32 tc, rm_measured_f32 t_ref, rm_measured_f32 h_ref, rm_measured_f32 n, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_watson_enthalpy`. Result in the unit of `h_ref`. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_watson_enthalpy_u((rm_measured){560.0, 5.6}, (rm_measured){350.0, 3.5}, (rm_measured){30000.0, 300}, (rm_measured){0.38, 0.0038}, (rm_measured){300.0, 3}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `watson_enthalpy`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `watson_enthalpy_propagate`

- **In plain words:** The uncertainty form of `watson_enthalpy`. Tells you the heat that turns one mole of liquid into gas at a new temperature. You know this heat at one other temperature.
- **Call:**

  ```c
  int32_t rm_chemprops_watson_enthalpy_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_watson_enthalpy_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_watson_enthalpy`. Result in the unit of `h_ref`. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {560.0, 350.0, 30000.0, 0.38, 300.0};
double u[] = {5.6, 3.5, 300, 0.0038, 3};
double gradient[5];
if (rm_chemprops_watson_enthalpy_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `watson_enthalpy`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `pitzer_enthalpy_u`

- **In plain words:** The uncertainty form of `pitzer_enthalpy`. Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.
- **Call:**

  ```c
  int32_t rm_chemprops_pitzer_enthalpy_u(rm_measured tc, rm_measured omega, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_pitzer_enthalpy_u_f32(rm_measured_f32 tc, rm_measured_f32 omega, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_pitzer_enthalpy`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_pitzer_enthalpy_u((rm_measured){560.0, 5.6}, (rm_measured){0.35, 0.0035}, (rm_measured){300.0, 3}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `pitzer_enthalpy`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `pitzer_enthalpy_propagate`

- **In plain words:** The uncertainty form of `pitzer_enthalpy`. Tells you the heat that turns one mole of liquid into gas at a given temperature. You need only the critical temperature and the acentric factor.
- **Call:**

  ```c
  int32_t rm_chemprops_pitzer_enthalpy_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_pitzer_enthalpy_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_pitzer_enthalpy`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {560.0, 0.35, 300.0};
double u[] = {5.6, 0.0035, 3};
double gradient[3];
if (rm_chemprops_pitzer_enthalpy_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `pitzer_enthalpy`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `riedel_enthalpy_u`

- **In plain words:** The uncertainty form of `riedel_enthalpy`. Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.
- **Call:**

  ```c
  int32_t rm_chemprops_riedel_enthalpy_u(rm_measured tc, rm_measured pc, rm_measured tb, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_riedel_enthalpy_u_f32(rm_measured_f32 tc, rm_measured_f32 pc, rm_measured_f32 tb, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_riedel_enthalpy`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_riedel_enthalpy_u((rm_measured){560.0, 5.6}, (rm_measured){4.5e6, 4.5e+04}, (rm_measured){350.0, 3.5}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `riedel_enthalpy`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `riedel_enthalpy_propagate`

- **In plain words:** The uncertainty form of `riedel_enthalpy`. Tells you the heat that turns one mole of liquid into gas at the normal boiling point. You need the critical point and the boiling point.
- **Call:**

  ```c
  int32_t rm_chemprops_riedel_enthalpy_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_riedel_enthalpy_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_riedel_enthalpy`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {560.0, 4.5e6, 350.0};
double u[] = {5.6, 4.5e+04, 3.5};
double gradient[3];
if (rm_chemprops_riedel_enthalpy_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `riedel_enthalpy`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `chen_enthalpy_u`

- **In plain words:** The uncertainty form of `chen_enthalpy`. Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.
- **Call:**

  ```c
  int32_t rm_chemprops_chen_enthalpy_u(rm_measured tc, rm_measured pc, rm_measured tb, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_chen_enthalpy_u_f32(rm_measured_f32 tc, rm_measured_f32 pc, rm_measured_f32 tb, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_chen_enthalpy`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_chen_enthalpy_u((rm_measured){560.0, 5.6}, (rm_measured){4.5e6, 4.5e+04}, (rm_measured){350.0, 3.5}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `chen_enthalpy`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `chen_enthalpy_propagate`

- **In plain words:** The uncertainty form of `chen_enthalpy`. Tells you the heat that turns one mole of liquid into gas at the normal boiling point. It is another way to do what `riedel_enthalpy` does.
- **Call:**

  ```c
  int32_t rm_chemprops_chen_enthalpy_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_chen_enthalpy_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_chen_enthalpy`. Result in J/mol. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {560.0, 4.5e6, 350.0};
double u[] = {5.6, 4.5e+04, 3.5};
double gradient[3];
if (rm_chemprops_chen_enthalpy_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `chen_enthalpy`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lorentz_sigma_u`

- **In plain words:** The uncertainty form of `lorentz_sigma`. Computes `lorentz_sigma`.
- **Call:**

  ```c
  int32_t rm_chemprops_lorentz_sigma_u(rm_measured sigma_i, rm_measured sigma_j, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lorentz_sigma_u_f32(rm_measured_f32 sigma_i, rm_measured_f32 sigma_j, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lorentz_sigma`. Result in caller input units. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_lorentz_sigma_u((rm_measured){3.0, 0.03}, (rm_measured){3.5, 0.035}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lorentz_sigma`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `lorentz_sigma_propagate`

- **In plain words:** The uncertainty form of `lorentz_sigma`. Computes `lorentz_sigma`.
- **Call:**

  ```c
  int32_t rm_chemprops_lorentz_sigma_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_lorentz_sigma_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_lorentz_sigma`. Result in caller input units. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {3.0, 3.5};
double u[] = {0.03, 0.035};
double gradient[2];
if (rm_chemprops_lorentz_sigma_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `lorentz_sigma`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `berthelot_epsilon_u`

- **In plain words:** The uncertainty form of `berthelot_epsilon`. Computes `berthelot_epsilon`.
- **Call:**

  ```c
  int32_t rm_chemprops_berthelot_epsilon_u(rm_measured eps_i, rm_measured eps_j, rm_measured k_ij, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_berthelot_epsilon_u_f32(rm_measured_f32 eps_i, rm_measured_f32 eps_j, rm_measured_f32 k_ij, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_berthelot_epsilon`. Result in caller input units. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_berthelot_epsilon_u((rm_measured){100.0, 1}, (rm_measured){120.0, 1.2}, (rm_measured){0.1, 0.001}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `berthelot_epsilon`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `berthelot_epsilon_propagate`

- **In plain words:** The uncertainty form of `berthelot_epsilon`. Computes `berthelot_epsilon`.
- **Call:**

  ```c
  int32_t rm_chemprops_berthelot_epsilon_propagate(const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_berthelot_epsilon_propagate_f32(const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_berthelot_epsilon`. Result in caller input units. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {100.0, 120.0, 0.1};
double u[] = {1, 1.2, 0.001};
double gradient[3];
if (rm_chemprops_berthelot_epsilon_propagate(x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `berthelot_epsilon`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `record_eval_u`

- **In plain words:** The uncertainty form of `record_eval`. Works out the property of a record at a temperature. It picks the right equation from the form of the record.
- **Call:**

  ```c
  int32_t rm_chemprops_record_eval_u(const RmChempropsRecord *record, rm_measured t, rm_measured_out *out, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_record_eval_u_f32(const RmChempropsRecord *record, rm_measured_f32 t, rm_measured_out_f32 *out, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. Each input is one `rm_measured` (`value`, `std_dev`). The result is one `rm_measured_out` with the value, the standard deviation and a note.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `std_dev` of each input | `double` | as the input | the standard deviation of the input | finite, not below 0 |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_record_eval`. Result in the unit of the record form. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
/* record: filled by rm_chemprops_parse_record */
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
if (rm_chemprops_record_eval_u(&record, (rm_measured){300.0, 3}, &result, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `record_eval`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

### `record_eval_propagate`

- **In plain words:** The uncertainty form of `record_eval`. Works out the property of a record at a temperature. It picks the right equation from the form of the record.
- **Call:**

  ```c
  int32_t rm_chemprops_record_eval_propagate(const RmChempropsRecord *record, const double *x, const double *u, const double *r, rm_measured_out *out, double *gradient, RmChempropsErrorDetail *detail);
  int32_t rm_chemprops_record_eval_propagate_f32(const RmChempropsRecord *record, const float *x, const float *u, const float *r, rm_measured_out_f32 *out, float *gradient, RmChempropsErrorDetail *detail);
  ```

  The first form uses `double`. The `_f32` form uses `float`. It computes in `double` and rounds once at the end. `x` holds the values, `u` the standard deviations, and `r` the optional correlation matrix (row-major, `NULL` for no correlation). `gradient` receives all partial derivatives, also those of an input with zero standard deviation.
- **Inputs:** all pointers must be readable, aligned and not null, except `r` and `detail`. The call writes the outputs only on success. Pass `NULL` for `detail` if you do not need the error detail.

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `double *` | as the inputs | the input values, in the order of the plain function | each finite |
  | `u` | `double *` | as the inputs | the standard deviations | finite, not below 0 |
  | `r` | `double *` | none | the correlation matrix, row-major | may be `NULL`; symmetric, unit diagonal, positive semidefinite |
  | `out` | `rm_measured_out *` | see Result | Receives value, standard deviation and note | not null |
  | `gradient` | `double *` | per input | Receives the partial derivatives | not null |
  | `detail` | `RmChempropsErrorDetail *` | none | Receives the error detail | may be `NULL` |

- **Result:** the function returns an `int32_t` status. The value has the same bits as the plain result of `rm_chemprops_record_eval`. Result in the unit of the record form. `note` is 0, or kind + 256 * (input position + 1): kind 1 `RM_CHEMPROPS_NOTE_NEAR_LIMIT` names an input whose interval of 2 standard deviations leaves its range. `rm_chemprops_note_text` gives the text of the kind.
- **Errors:** status `RM_CHEMPROPS_NULL_POINTER` (3) when a required pointer is `NULL`. Status `RM_CHEMPROPS_INVALID_INPUT` (1) when a standard deviation is negative, infinite or NaN (`detail.field` is `std_dev`), when the correlation matrix is not valid (`detail.field` is `r`), or as for the plain function. Status `RM_CHEMPROPS_NO_VALUE` (2) when the result has no standard deviation here, for example near a pole. A failed call writes no output.
- **Example:**

```c
/* record: filled by rm_chemprops_parse_record */
RmChempropsErrorDetail detail = {0};
rm_measured_out result = {0};
double x[] = {300.0};
double u[] = {3};
double gradient[1];
if (rm_chemprops_record_eval_propagate(&record, x, u, NULL, &result, gradient, &detail) == RM_CHEMPROPS_OK) {
    printf("%.15g +/- %.15g\n", result.value, result.std_dev);
}
```

- **Method:** first-order propagation with the full gradient of `record_eval`: the variance is the sum of g[i] g[j] u[i] u[j] r[i][j] over all input pairs.

## Errors

A status code of 0 means success. Any other code is a failure.

- The kind of a failure is `rm_chemprops_error_kind(code)`, which is `code & 255`.
- A failure at argument number `p` (counted from 0, in the order of the declaration) has the code `kind + 256 * (p + 1)`. The position is `code / 256 - 1`. The value -1 means that no position is known.
- The library checks the required pointers in the order of the arguments, before it works out anything.

| Constant | Kind | Name from `rm_chemprops_error_kind_name(code)` | Meaning |
|---|---:|---|---|
| `RM_CHEMPROPS_OK` | 0 | `ok` | The call worked |
| `RM_CHEMPROPS_INVALID_INPUT` | 1 | `invalid_input` | An input is outside its limits |
| `RM_CHEMPROPS_NO_VALUE` | 2 | `no_value` | No value exists for these inputs |
| `RM_CHEMPROPS_NULL_POINTER` | 3 | `null_pointer` | A required pointer is `NULL` |
| `RM_CHEMPROPS_PANIC` | 4 | `panic` | An internal fault was caught. Report it |
| `RM_CHEMPROPS_UNKNOWN_ERROR` | 5 | `unknown_error` | Any other failure |

An unknown low byte has the name `unknown`.

The error detail is a `RmChempropsErrorDetail`:

| Field | C type | Meaning |
|---|---|---|
| `code` | `int32_t` | The complete status code |
| `set` | `uint32_t` | Bits for the numeric fields that are set |
| `expected`, `found`, `index` | `uint64_t` | Expected integer, found integer, index of the fault |
| `expected_value`, `found_value` | `double` | Expected and found real values |
| `field` | `char[32]` | The name of the input at fault. For a null pointer: the C argument name |
| `reason` | `char[128]` | The reason, in words |

- The bits are `RM_CHEMPROPS_DETAIL_EXPECTED` (1), `RM_CHEMPROPS_DETAIL_FOUND` (2), `RM_CHEMPROPS_DETAIL_INDEX` (4), `RM_CHEMPROPS_DETAIL_EXPECTED_VALUE` (8) and `RM_CHEMPROPS_DETAIL_FOUND_VALUE` (16).
- The library does not set the numeric fields now. Read `field` and `reason`.
- Strings are UTF-8 and end with a zero byte. The library cuts a long string at a character boundary.
- The library does not allocate an error text. You do not free anything.
- The default build catches an internal panic and reports kind 4.

## Number types

- `double` is the main type. The `_f32` functions take and give `float`. They compute in `double` and round once at the end.
- Statuses and booleans are `int32_t`. `rm_chemprops_is_inchikey` writes 0 or 1.
- Lengths and counts are `size_t` or `uint64_t`.
- Text is a `const char *` with a `size_t` length. It is UTF-8 and needs no zero byte at the end.
- `RmChempropsRecord` holds the numbers of one parsed line: `int32_t present`, `int32_t form`, `uint64_t count`, `double tmin`, `double tmax` and `double coefficients[8]`. It holds no text. A blank or comment line gives `present = 0`. The `_f32` parser also stores `double` coefficients.
- The form codes 0 to 11 are Antoine, Wagner25, Wagner36, Dippr100, Dippr101, Dippr102, Dippr104, Dippr105, Dippr106, Dippr107, Nasa7 and Shomate. Make a record with `rm_chemprops_parse_record`: do not fill the fields by hand.
- **Threads:** the library keeps no error state. Each call uses the `out` and `detail` objects of the caller. Many threads may read the same input. Each thread needs its own `out` and `detail`, or the threads must take turns.

## Accuracy

The library was compared with an independent calculation made with 60 digits. The comparison covers 59 functions, in `double` and in `float`. It has 2,228 test rows, and 1,102 of them expect an error.

- The largest error is 105.8 for `double` and 0.4694 for `float`. The unit is the rounding step of the type, times the size of the result.
- The inputs of the comparison are invented. The comparison checks the equations. It does not measure how close the equations are to a real chemical.
- Each test row has its own bound, and every row stays inside its bound.

The full result is in [the validation report](https://github.com/ricemath/ricemath-chem-props/blob/main/docs/validation-report.json).

## Release notes

The C library has no release of its own. It is in this repository and not in a package registry. It has the same functions as the Rust crate, so the Rust releases are the releases of the functions. Newest first:

- **Rust 0.1.1 (2026-12-08):** patch release of the crate `ricemath-chem-props` on crates.io. The functions do not change.
- **Rust 0.1.0 (2026-12-07):** first release. It has 59 functions for `f32` and `f64`. The library holds no property data. You give all coefficients.

The C interface adds `is_inchikey` and the three helpers for errors and the version. See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-chem-props/blob/main/CHANGELOG.md).

## Help

If you find a fault or have a question, open an issue on [the issues page](https://github.com/ricemath/ricemath-chem-props/issues).


## Technical notes

These notes are for people who work on the binding.

**Build and header**

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-chem-props-capi
```

The Linux outputs are `target/release/libricemath_chem_props_capi.a` and
`target/release/libricemath_chem_props_capi.so`. Include
`capi/include/ricemath_chemprops.h`. These Linux C99 commands build and run the
example with the static library, then with the shared library:

```sh
mkdir -p target/capi
cc -std=c99 -I capi/include capi/examples/example.c target/release/libricemath_chem_props_capi.a -ldl -lpthread -lm -o target/capi/example-static
target/capi/example-static
cc -std=c99 -I capi/include capi/examples/example.c -L target/release -lricemath_chem_props_capi -Wl,-rpath,'$ORIGIN/../release' -o target/capi/example-shared
target/capi/example-shared
```

The runtime path resolves relative to the shared example executable. For another
installation layout, adjust it to the directory containing the shared library.
The header also supports C++11 through `extern "C"`.

Generate the header from the C boundary with `python3 -I tools/gen_capi.py`;
`python3 -I tools/gen_capi.py --check` verifies that it is current. Do not edit the
header by hand. The gate checks its declarations against exported symbols.

**Names, arguments and outputs**

A core function `name` becomes `rm_chemprops_name` for `double` and
`rm_chemprops_name_f32` for `float`. The `_f32` entries compute through the core's
`f64` path and round once at the end. Text and record representations remain the
same for both entries. The three helpers have no `_f32` variant.

Numerical entries return an `int32_t` status code and write through `out` only on
success. `out` precedes the final, optional `RmChempropsErrorDetail *detail`.
A successful call clears the whole detail; a failed call replaces the whole detail
and leaves `out` unchanged. Pass `NULL` for detail when it is not needed.

Every required pointer must be nonnull, even for an empty slice. Inputs must be
aligned and readable for the stated length; outputs and nonnull detail must be
aligned, writable, and disjoint from inputs and each other. A null check cannot
validate a dangling pointer or an undersized buffer. Fixed arrays have no length
argument: provide exactly the documented number of readable elements.
Text inputs are UTF-8 byte spans with explicit `size_t` lengths, without a required
trailing zero. `is_inchikey` writes an `int32_t` boolean, 0 or 1.

Temperatures are K, pressures Pa, molar volumes m³/mol, molar mass `mw` g/mol,
viscosities Pa s, and conductivities W/(m K). Antoine and DIPPR units follow the
caller coefficients. Consult the corresponding [core module](https://github.com/ricemath/ricemath-chem-props/blob/main/src/) and
[specification](https://github.com/ricemath/ricemath-chem-props/blob/main/spec/) for domains, coefficient order, and each method's units.

**Threads**

The boundary has no stored error state. Each call uses the caller's output and
detail objects. Concurrent callers may share immutable inputs and must use separate
writable outputs and details, or synchronize access themselves.

**Function table**

Each row names both C entries explicitly. Arguments below omit `out` and `detail`,
which follow in that order; real scalars and arrays use `double` in the first entry
and `float` in the `_f32` entry. Each returns `int32_t` status. The output column
describes `*out`. Rust targets are relative to `ricemath_chem_props`.

| C functions | Input arguments, in order | Output | Rust function |
|---|---|---|---|
| `rm_chemprops_is_inchikey`, `rm_chemprops_is_inchikey_f32` | `const char *key, size_t key_len` | int32_t, 0 or 1 | `is_inchikey` |
| `rm_chemprops_cg_tc`, `rm_chemprops_cg_tc_f32` | `real sum` | real | `constantinou_gani::cg_tc` |
| `rm_chemprops_cg_pc`, `rm_chemprops_cg_pc_f32` | `real sum` | real | `constantinou_gani::cg_pc` |
| `rm_chemprops_cg_vc`, `rm_chemprops_cg_vc_f32` | `real sum` | real | `constantinou_gani::cg_vc` |
| `rm_chemprops_cg_tb`, `rm_chemprops_cg_tb_f32` | `real sum` | real | `constantinou_gani::cg_tb` |
| `rm_chemprops_cg_tm`, `rm_chemprops_cg_tm_f32` | `real sum` | real | `constantinou_gani::cg_tm` |
| `rm_chemprops_cg_omega`, `rm_chemprops_cg_omega_f32` | `real sum` | real | `constantinou_gani::cg_omega` |
| `rm_chemprops_rackett_volume`, `rm_chemprops_rackett_volume_f32` | `real tc, real pc, real zra, real t` | real | `density::rackett_volume` |
| `rm_chemprops_rackett_volume_ref`, `rm_chemprops_rackett_volume_ref_f32` | `real tc, real zra, real t_ref, real v_ref, real t` | real | `density::rackett_volume_ref` |
| `rm_chemprops_costald_volume`, `rm_chemprops_costald_volume_f32` | `real tc, real v_star, real omega, real t` | real | `density::costald_volume` |
| `rm_chemprops_dippr_100`, `rm_chemprops_dippr_100_f32` | `const real *c, real t (array: 5 elements)` | real | `dippr::dippr_100` |
| `rm_chemprops_dippr_101`, `rm_chemprops_dippr_101_f32` | `const real *c, real t (array: 5 elements)` | real | `dippr::dippr_101` |
| `rm_chemprops_dippr_102`, `rm_chemprops_dippr_102_f32` | `const real *c, real t (array: 4 elements)` | real | `dippr::dippr_102` |
| `rm_chemprops_dippr_104`, `rm_chemprops_dippr_104_f32` | `const real *c, real t (array: 5 elements)` | real | `dippr::dippr_104` |
| `rm_chemprops_dippr_105`, `rm_chemprops_dippr_105_f32` | `const real *c, real t (array: 4 elements)` | real | `dippr::dippr_105` |
| `rm_chemprops_dippr_106`, `rm_chemprops_dippr_106_f32` | `const real *c, real tc, real t (array: 5 elements)` | real | `dippr::dippr_106` |
| `rm_chemprops_dippr_107`, `rm_chemprops_dippr_107_f32` | `const real *c, real t (array: 5 elements)` | real | `dippr::dippr_107` |
| `rm_chemprops_group_sum`, `rm_chemprops_group_sum_f32` | `const real *counts, size_t counts_len, const real *values, size_t values_len` | real | `groups::group_sum` |
| `rm_chemprops_joback_tb`, `rm_chemprops_joback_tb_f32` | `real sum` | real | `joback::joback_tb` |
| `rm_chemprops_joback_tm`, `rm_chemprops_joback_tm_f32` | `real sum` | real | `joback::joback_tm` |
| `rm_chemprops_joback_tc`, `rm_chemprops_joback_tc_f32` | `real tb, real sum` | real | `joback::joback_tc` |
| `rm_chemprops_joback_pc`, `rm_chemprops_joback_pc_f32` | `real atoms, real sum` | real | `joback::joback_pc` |
| `rm_chemprops_joback_vc`, `rm_chemprops_joback_vc_f32` | `real sum` | real | `joback::joback_vc` |
| `rm_chemprops_joback_hf`, `rm_chemprops_joback_hf_f32` | `real sum` | real | `joback::joback_hf` |
| `rm_chemprops_joback_gf`, `rm_chemprops_joback_gf_f32` | `real sum` | real | `joback::joback_gf` |
| `rm_chemprops_joback_hvap`, `rm_chemprops_joback_hvap_f32` | `real sum` | real | `joback::joback_hvap` |
| `rm_chemprops_joback_hfus`, `rm_chemprops_joback_hfus_f32` | `real sum` | real | `joback::joback_hfus` |
| `rm_chemprops_joback_cp`, `rm_chemprops_joback_cp_f32` | `const real *sums, real t (array: 4 elements)` | real | `joback::joback_cp` |
| `rm_chemprops_joback_viscosity`, `rm_chemprops_joback_viscosity_f32` | `real mw, const real *sums, real t (array: 2 elements)` | real | `joback::joback_viscosity` |
| `rm_chemprops_lydersen_tc`, `rm_chemprops_lydersen_tc_f32` | `real tb, real sum` | real | `lydersen::lydersen_tc` |
| `rm_chemprops_lydersen_pc`, `rm_chemprops_lydersen_pc_f32` | `real mw, real sum` | real | `lydersen::lydersen_pc` |
| `rm_chemprops_lydersen_vc`, `rm_chemprops_lydersen_vc_f32` | `real sum` | real | `lydersen::lydersen_vc` |
| `rm_chemprops_nasa7_cp_r`, `rm_chemprops_nasa7_cp_r_f32` | `const real *a, real t (array: 7 elements)` | real | `nasa::nasa7_cp_r` |
| `rm_chemprops_nasa7_h_rt`, `rm_chemprops_nasa7_h_rt_f32` | `const real *a, real t (array: 7 elements)` | real | `nasa::nasa7_h_rt` |
| `rm_chemprops_nasa7_s_r`, `rm_chemprops_nasa7_s_r_f32` | `const real *a, real t (array: 7 elements)` | real | `nasa::nasa7_s_r` |
| `rm_chemprops_nasa9_cp_r`, `rm_chemprops_nasa9_cp_r_f32` | `const real *a, real t (array: 9 elements)` | real | `nasa::nasa9_cp_r` |
| `rm_chemprops_nasa9_h_rt`, `rm_chemprops_nasa9_h_rt_f32` | `const real *a, real t (array: 9 elements)` | real | `nasa::nasa9_h_rt` |
| `rm_chemprops_nasa9_s_r`, `rm_chemprops_nasa9_s_r_f32` | `const real *a, real t (array: 9 elements)` | real | `nasa::nasa9_s_r` |
| `rm_chemprops_shomate_cp`, `rm_chemprops_shomate_cp_f32` | `const real *c, real t (array: 8 elements)` | real | `nasa::shomate_cp` |
| `rm_chemprops_shomate_enthalpy`, `rm_chemprops_shomate_enthalpy_f32` | `const real *c, real t (array: 8 elements)` | real | `nasa::shomate_enthalpy` |
| `rm_chemprops_shomate_entropy`, `rm_chemprops_shomate_entropy_f32` | `const real *c, real t (array: 8 elements)` | real | `nasa::shomate_entropy` |
| `rm_chemprops_letsou_stiel_viscosity`, `rm_chemprops_letsou_stiel_viscosity_f32` | `real tc, real pc, real omega, real mw, real t` | real | `transport::letsou_stiel_viscosity` |
| `rm_chemprops_chapman_enskog_viscosity`, `rm_chemprops_chapman_enskog_viscosity_f32` | `real mw, real sigma, real eps_k, real t` | real | `transport::chapman_enskog_viscosity` |
| `rm_chemprops_sato_riedel_conductivity`, `rm_chemprops_sato_riedel_conductivity_f32` | `real tc, real tb, real mw, real t` | real | `transport::sato_riedel_conductivity` |
| `rm_chemprops_eucken_conductivity`, `rm_chemprops_eucken_conductivity_f32` | `real mw, real cv, real eta` | real | `transport::eucken_conductivity` |
| `rm_chemprops_eucken_modified_conductivity`, `rm_chemprops_eucken_modified_conductivity_f32` | `real mw, real cv, real eta` | real | `transport::eucken_modified_conductivity` |
| `rm_chemprops_antoine_pressure`, `rm_chemprops_antoine_pressure_f32` | `real a, real b, real c, real t` | real | `vapor::antoine_pressure` |
| `rm_chemprops_antoine_temperature`, `rm_chemprops_antoine_temperature_f32` | `real a, real b, real c, real p` | real | `vapor::antoine_temperature` |
| `rm_chemprops_wagner_pressure`, `rm_chemprops_wagner_pressure_f32` | `const real *coef, real tc, real pc, real t (array: 4 elements)` | real | `vapor::wagner_pressure` |
| `rm_chemprops_wagner36_pressure`, `rm_chemprops_wagner36_pressure_f32` | `const real *coef, real tc, real pc, real t (array: 4 elements)` | real | `vapor::wagner36_pressure` |
| `rm_chemprops_lee_kesler_pressure`, `rm_chemprops_lee_kesler_pressure_f32` | `real tc, real pc, real omega, real t` | real | `vapor_cs::lee_kesler_pressure` |
| `rm_chemprops_ambrose_walton_pressure`, `rm_chemprops_ambrose_walton_pressure_f32` | `real tc, real pc, real omega, real t` | real | `vapor_cs::ambrose_walton_pressure` |
| `rm_chemprops_acentric_factor`, `rm_chemprops_acentric_factor_f32` | `real pc, real psat` | real | `vapor_cs::acentric_factor` |
| `rm_chemprops_lee_kesler_acentric`, `rm_chemprops_lee_kesler_acentric_f32` | `real tc, real pc, real tb` | real | `vapor_cs::lee_kesler_acentric` |
| `rm_chemprops_watson_enthalpy`, `rm_chemprops_watson_enthalpy_f32` | `real tc, real t_ref, real h_ref, real n, real t` | real | `vaporization::watson_enthalpy` |
| `rm_chemprops_pitzer_enthalpy`, `rm_chemprops_pitzer_enthalpy_f32` | `real tc, real omega, real t` | real | `vaporization::pitzer_enthalpy` |
| `rm_chemprops_riedel_enthalpy`, `rm_chemprops_riedel_enthalpy_f32` | `real tc, real pc, real tb` | real | `vaporization::riedel_enthalpy` |
| `rm_chemprops_chen_enthalpy`, `rm_chemprops_chen_enthalpy_f32` | `real tc, real pc, real tb` | real | `vaporization::chen_enthalpy` |
| `rm_chemprops_parse_record`, `rm_chemprops_parse_record_f32` | `const char *line, size_t line_len` | RmChempropsRecord | `loader::parse_record` |
| `rm_chemprops_record_eval`, `rm_chemprops_record_eval_f32` | `const RmChempropsRecord *record, real t` | real | `loader::record_eval` |

| Helper C function | Arguments | Return value | Rust target |
|---|---|---|---|
| `rm_chemprops_error_kind` | `int32_t code` | `int32_t` low byte | C boundary helper |
| `rm_chemprops_error_kind_name` | `int32_t code` | `const char *` static kind name | C boundary helper |
| `rm_chemprops_version` | `void` | `const char *` static version | `VERSION` |

`RmChempropsRecord` owns the numeric portion of a parsed record: `int32_t present`,
`int32_t form`, `uint64_t count`, `double tmin`, `double tmax`, and
`double coefficients[8]`. It holds no borrowed strings. Blank and comment lines
succeed with a zeroed record (`present = 0`); evaluation requires `present = 1`.
The `_f32` parser still stores double coefficients. Form codes, in order 0 to 11,
are Antoine, Wagner25, Wagner36, Dippr100, Dippr101, Dippr102, Dippr104, Dippr105,
Dippr106, Dippr107, Nasa7, and Shomate. Prefer parsing to constructing these fields.

**Example check**

[`capi/examples/example.c`](https://github.com/ricemath/ricemath-chem-props/blob/main/capi/examples/example.c) is a C99 program using the
standard library and this header. Its invented inputs describe no compound. It
checks each status before printing five typical results from different modules,
including one `_f32` result, then prints the full detail of an invalid temperature.
Double results use `%.15g`; the float result uses `%.6g` after promotion to double.

The gate compiles and runs it against both library forms and compares each output
with this block. It skips that comparison when `cc` is unavailable.

<!-- expected output of capi/examples/example.c -->

```text
antoine_pressure = 1.22527985738286
dippr_100 = 152
rackett_volume = 0.00011503150432343
joback_tb_f32 = 298
eucken_conductivity = 0.0129025136302816
error code=1025 kind=1 name=invalid_input position=3 field=t reason=must be finite and greater than 0
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-chem-props/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not in this language: record_eval_propagate, record_eval_u, eucken_conductivity_propagate, eucken_conductivity_u, eucken_modified_conductivity_propagate, eucken_modified_conductivity_u, antoine_pressure_propagate, antoine_pressure_u, antoine_temperature_propagate, antoine_temperature_u, acentric_factor_propagate, acentric_factor_u, ambrose_walton_pressure_propagate, ambrose_walton_pressure_u, lee_kesler_acentric_propagate, lee_kesler_acentric_u, lee_kesler_pressure_propagate, lee_kesler_pressure_u, chen_enthalpy_propagate, chen_enthalpy_u, pitzer_enthalpy_propagate, pitzer_enthalpy_u, riedel_enthalpy_propagate, riedel_enthalpy_u, watson_enthalpy_propagate, watson_enthalpy_u, joback_vc_u, joback_vc_propagate, joback_hf_u, joback_hf_propagate, joback_gf_u, joback_gf_propagate, joback_hvap_u, joback_hvap_propagate, joback_hfus_u, joback_hfus_propagate, lydersen_tc_u, lydersen_tc_propagate, lydersen_pc_u, lydersen_pc_propagate, lydersen_vc_u, lydersen_vc_propagate, lorentz_sigma_u, lorentz_sigma_propagate, berthelot_epsilon_u, berthelot_epsilon_propagate, letsou_stiel_viscosity_u, letsou_stiel_viscosity_propagate, chapman_enskog_viscosity_u, chapman_enskog_viscosity_propagate, sato_riedel_conductivity_u, sato_riedel_conductivity_propagate, cg_tc_u, cg_tc_propagate, cg_pc_u, cg_pc_propagate, cg_vc_u, cg_vc_propagate, cg_tb_u, cg_tb_propagate, cg_tm_u, cg_tm_propagate, cg_omega_u, cg_omega_propagate, rackett_volume_u, rackett_volume_propagate, rackett_volume_ref_u, rackett_volume_ref_propagate, costald_volume_u, costald_volume_propagate, joback_tb_u, joback_tb_propagate, joback_tm_u, joback_tm_propagate, joback_tc_u, joback_tc_propagate, joback_pc_u, joback_pc_propagate, batch_kernel, dippr_100_batch, nasa7_cp_r_batch, shomate_cp_batch (the batch functions of the Rust crate)..
