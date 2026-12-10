# Changelog

All notable changes to this module are in this file.
The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`.

## [0.1.1]

- First Go release.
- All 60 functions of the Rust crate: vapor pressure, DIPPR forms, NASA and Shomate polynomials, liquid volume, transport properties, enthalpy of vaporization, Joback, Lydersen and Constantinou-Gani estimates, group sums, and the record loader.
- `float32` and `float64` through the `Float` type set.
- Error values `ErrInvalidInput` and `ErrNoValue`.
