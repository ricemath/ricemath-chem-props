# Contributing to chemprops for Go

The Go code is a port. The behaviour comes from the Rust crate and from spec/ in this repository. A change starts there.

## Test

- Run `go test ./...` in go/.
- Run `tools/gate.sh` in the repository root for all checks. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `go build`, `go vet`, `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The configuration of golangci-lint is in .golangci.yml. Formatting commands must print nothing.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures in the repository. The gate checks this. Do not edit them.

## Report problems

Open an issue at https://github.com/ricemath/ricemath-chem-props/issues.
