import re, sys
sys.path.insert(0, "tools")
import check_pages as cp

fm = open("docs/pages/functions.md", encoding="utf-8").read()
intro = re.search(r"## In plain words\n\n(.*?)\n\n## Words to know", fm, re.S).group(1)
body = open("docs/worker-notes/functions_body.md", encoding="utf-8").read()
names = open("docs/worker-notes/index.txt").read().split("\n")
plain = {}
for m in re.finditer(r"^### `(\w+)`\n\n- \*\*In plain words:\*\* (.*)$", body, re.M):
    plain[m.group(1)] = m.group(2)
first = {n: plain[n].split(". ")[0].rstrip(".") + "." for n in names}
index = "| Function | What it does |\n|---|---|\n" + "\n".join(
    "| [`%s`](#%s) | %s |" % (n, n.lower(), first[n]) for n in names) + "\n"

example_errors = '''package main

import (
	"errors"
	"fmt"
	"math"

	chemprops "ricemath.com/chem-props"
)

func main() {
	_, err := chemprops.AntoinePressure(math.NaN(), 1500.0, -60.0, 200.0)
	fmt.Printf("invalid input: %t\\n", errors.Is(err, chemprops.ErrInvalidInput))
	var invalid *chemprops.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument: %s; reason: %s\\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("error: %v\\n", err)
}
'''
example_value = '''package main

import (
	"fmt"

	chemprops "ricemath.com/chem-props"
)

func main() {
	pressure, err := chemprops.AntoinePressure(10.2, 1600.0, -50.0, 350.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("value: %.10g\\n", pressure)
}
'''
example_key = '''package main

import (
	"fmt"

	chemprops "ricemath.com/chem-props"
)

func main() {
	fmt.Printf("valid key: %t\\n", chemprops.IsInchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"))
}
'''
antoine = re.search(r'### `AntoinePressure`.*?```text\n(.*?)\n```', body, re.S).group(1).split(': ')[1]
BASE = cp.BASE
page = f"""# chemprops, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/chem-props.svg)](https://pkg.go.dev/ricemath.com/chem-props)

{cp.LANGUAGES_LINE}

{intro}

The Go package is `ricemath.com/chem-props`. Its import name is `chemprops`. It has no other module and no cgo. It is a port of the Rust crate `ricemath-chem-props`.

## Install

The Go package has no release yet, so `go get` does not work today. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-chem-props.git
cd ricemath-chem-props/go
go build ./...
go test ./...
```

To use the package in your own program, make a Go workspace file next to your module. Run `go work init . ./ricemath-chem-props/go` there, with the checkout inside your folder.

- **Go version:** 1.24 or newer.
- **Platforms:** the package is pure Go, with the standard library only. It builds for linux/amd64, linux/arm64, linux/s390x, darwin/arm64, windows/amd64 and js/wasm.
- **Import line:**

```go
import chemprops "ricemath.com/chem-props"
```

## Quick start

A complete program that checks the form of a key:

```go
{example_key.rstrip()}
```

```text
valid key: true
```

A complete program that gets a number from a function:

```go
{example_value.rstrip()}
```

```text
value: {antoine}
```

A complete program that shows an error and tests it with `errors.Is` and `errors.As`:

```go
{example_errors.rstrip()}
```

```text
invalid input: true
argument: a; reason: must be finite
error: invalid input a: must be finite
```

## Functions

Each name links to its section. All numerical functions are generic over `T Float`.

{index}
{body.rstrip()}

## Errors

A numerical function returns `(T, error)`. The error is `nil` or one of two types:

- `*InvalidInputError` has the fields `Name` (the argument) and `Reason` (what is wrong). `errors.Is(err, chemprops.ErrInvalidInput)` is true for it.
- `*NoValueError` has the field `Reason`. `errors.Is(err, chemprops.ErrNoValue)` is true for it. It means that the arguments are valid and the result has no value, for example when the result does not fit in the number type.

Use `errors.Is` to find the kind of error. Use `errors.As` with a pointer to `*chemprops.InvalidInputError` or `*chemprops.NoValueError` to read the fields. A function checks its arguments in the order of its signature and returns the first bad one. `IsInchikey` gives no error.

## Number types

`Float` is the type set `~float32 | ~float64`. A function takes `float32`, `float64` and named types with those underlying types. The result has the type of the arguments. A `float32` function computes in `float64` and rounds the final result once. Arrays of coefficients, such as `[5]T`, have the same type `T` as the other arguments.

Units are K for temperature, Pa for pressure, m³/mol for molar volume, J/mol for enthalpy, J/(mol K) for heat capacity and entropy, Pa s for viscosity, W/(m K) for thermal conductivity and g/mol for molar mass. A function with your own coefficients gives its result in the units of those coefficients.

## Accuracy

Go results can differ from Rust results in the last bits. They are not guaranteed to be bit-identical to Rust. The Go tests compare every result with a reference value, within the same bounds as the Rust tests. The largest allowed error of a row is a small multiple of the machine epsilon of the number type (2^-52 for `float64`, 2^-23 for `float32`), times a scale for that row. A zero scale needs the exact value. These checks measure the equation evaluation on invented inputs. They do not measure how well the coefficients that you supply fit a real chemical.

## Release notes

Newest first. This list holds only what a Go user can see. The full list is in [CHANGELOG.md]({BASE}CHANGELOG.md).

- **Go 0.1.1:** the first Go version. It is in this repository and has no release tag yet. It has all 60 functions of the Rust crate, `float32` and `float64` through the `Float` type set, and the error values `ErrInvalidInput` and `ErrNoValue`.

The Rust crate `ricemath-chem-props` has releases 0.1.1 (2026-12-08) and 0.1.0 (2026-12-07) on crates.io. The Go version number follows the version of the Rust crate. Each Go release will be a git tag of the form `go/vX.Y.Z`. Version v0 makes no stability promise.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-chem-props/issues). More Go text is in [docs/go.md]({BASE}docs/go.md) and the package documentation is at https://pkg.go.dev/ricemath.com/chem-props.

## Technical notes

- The package follows the Rust crate function by function. The port map from Rust names to Go names is in [docs/go.md]({BASE}docs/go.md).
- Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product before the addition, so no processor fuses it into an FMA (fused multiply-add).
- The Go tests replay the generated test tables of the repository (`tests/fixtures/values.tsv`, `values_f32.tsv`, `cases.tsv` and `records.tsv`). They do not change these tables. They also check error order, identities, endpoints and `float32` rounding.
- The test `go/readme_examples_test.go` runs each example block of this page and compares its output with the text block after it.
- The gate runs `nice -n 10 tools/gate.sh`. Its last line is `GATE GREEN`. From `go/`, the commands `go build ./...`, `go vet ./...` and `go test -race -count=1 ./...` run the same checks.

{cp.FOOTER}"""
open("go/README.md", "w", encoding="utf-8").write(page)
