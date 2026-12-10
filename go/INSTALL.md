# Install chemprops for Go

## Requirements

- Go 1.24 or newer (the `go` line of go.mod).
- No C compiler. The package is pure Go.

## Install

```sh
go get ricemath.com/chem-props@latest
```

To fix a version, use `@v0.1.1`:

```sh
go get ricemath.com/chem-props@v0.1.1
```

Import the package:

```go
import "ricemath.com/chem-props"
```

The package name is `chemprops`.

## Check

```go
package main

import (
	"fmt"

	chemprops "ricemath.com/chem-props"
)

func main() { fmt.Println(chemprops.Version, chemprops.IsInchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N")) }
```

## Direct access

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository, which Go reads from 1.25.

## Offline builds

Run `go mod vendor` in your application while you have network access. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-chem-props
cd ricemath-chem-props/go
go test ./...
```

The tests that read the repository run only in a clone.

## For maintainers

If the folder go/cgo exists, it holds the cgo package. It builds only with the tag `ricemath_capi`.
