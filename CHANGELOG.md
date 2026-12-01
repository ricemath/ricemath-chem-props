# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1).
- Shared API: the sealed `Float` trait (f32, f64; computation in f64), `Error` with the input checks,
  the compound key `Compound` (name, InChIKey, PubChem CID; no CAS number), `GAS_CONSTANT`.
- Antoine (`antoine_pressure`, `antoine_temperature`), Wagner (`wagner_pressure`,
  `wagner36_pressure`) and `group_sum`, with unit tests and the replay of every fixture row (f64
  and f32).
- Stub modules and specs for the corresponding-states vapor pressure, the DIPPR forms, the NASA and
  Shomate polynomials, Rackett and COSTALD, the transport estimates, the enthalpy of vaporization,
  Joback, Lydersen, Constantinou-Gani and the record loader; fixtures for all of them from an mpmath
  oracle with a second route; fixture and spec checks in the gate. No property data is embedded.
