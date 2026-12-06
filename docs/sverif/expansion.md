# Expansion after release 0.1

This is a proposal, not a change to release scope or to the task plan. The candidates below
extend shelf row THERMO-5, `ricemath-chem-props`. Signatures are sketches, not public commitments.
The four draft specs use the existing spec field set and remain outside `spec/`.

## Evidence and licence boundary

Read: `PLAN.md` (scope, data rules, G1–G8 and Later), `PROVENANCE.md`, the twelve
`spec/*.yaml` contracts, `src/lib.rs` exports, the density/NASA/transport module docs,
and `docs/sverif/dod.md` (especially D1.15–16, D2.13–14, D3 and D5–D7).
The plan does not give a separate exclusion rationale for each later method: the recorded
reason is the reduced release scope. The table distinguishes that reason from new assessments.

SKIPPED: upstream downloads, pinned upstream function inventories and adjacent module docstrings;
network access is prohibited for this session. No download was attempted. `PROVENANCE.md` lists
`chemicals` code as version “any”, with reading prohibited; it supplies no usable upstream pin.
No property-library code, tests or data were read or run. No external licence text was checked.
Source terms below are the repository's recorded terms, not a fresh legal clearance.
Original-paper citations remain `read: none`, `locator: missing`; paper titles are metadata.
The skipped inventories prevent a claim of upstream completeness or research readiness for
methods whose equations are absent here. Those candidates need a source-review task first.

Source keys used in every table row:

- **OWN**: design derived from this repository's API; repository `LICENSE-MIT` /
  `LICENSE-APACHE` terms. No upstream function or external data is claimed.
- **W**: Wagner (1973), from `spec/vapor.yaml`; publisher copyright; equation use only,
  caller coefficients. **R**: Rackett (1970), Spencer and Danner (1972), from
  `spec/density.yaml`; publisher copyright; caller parameters.
- **N**: McBride, Zehe and Gordon (2002), NASA/TP-2002-211556, from `spec/nasa.yaml`;
  US government work, public use permitted per provenance; coefficient tables require a
  provenance row and NOTICE before inclusion. **E**: Eucken relation metadata in
  `spec/transport.yaml`; textbook attribution recalled, text unread, publisher copyright.
- **D**: DIPPR equation-form metadata in `spec/dippr.yaml`; no document read and no
  coefficient redistribution permission established; caller coefficients only.
- **NEW**: no adequate permitted equation source identified in repository; licence and
  source review, followed by a provenance row, must precede reading or implementation.
- **DATA**: only the original Joback/Lydersen/Constantinou-Gani papers (publisher copyright,
  parameters treated as facts by plan file 32), NASA report (public use plus NOTICE), or
  CoolProp fluid constants (MIT plus notice and per-fluid EOS citations). No pinned tables
  verified here; each table's source terms need an owner check and provenance row first.

## Candidate table

All sketches use `T: Float`; `Result<T, Error>` is abbreviated `R<T>` only in this table.
O means an independent mpmath equation at 60 digits; S means a distinct 120-digit evaluation;
P means Rust properties. X is SKIPPED for every candidate: no permitted installed independent
library or pinned comparison results are available. Property checks alone cannot validate a
new correlation's constants. All candidates retain caller coefficients unless explicitly DATA.

Sizes count medium rows: **core** includes Rust, spec, O/S oracle work and generated fixtures;
a single function costs 1–2 rows. **B5** adds five separate medium binding rows per function:
C, wasm, Go, ctypes and pyo3. Pyo3 is a new surface, not assumed present (D5.11).
These are separate work packets, not permission to edit the oracle from a function row.
Each added function also needs review of present Perl, MATLAB, Excel and XLL coverage; those
extra surfaces are not included in B5 and must be sized before promising the full done bar.
No core dependency beyond libm is proposed; all tests must take less than one minute each.

| ID / kind | Name and Rust signature sketch | User reason and its source | Source / licence / data | Oracle | Size | Needs / exclusion assessment / owner |
|---|---|---|---|---|---|---|
| C1 Convenience | `rackett_density(tc:T, pc:T, zra:T, mw:T, t:T) -> R<T>` | Users need kg/m³ from a volume estimate; frequent mass-balance use inferred from `rackett_volume` and PLAN units. | OWN + R; caller parameters, mw in g/mol; no data. | O/S/P | core 1–2 + B5 | Single f64 evaluation before reciprocal and final rounding; stays THERMO-5. |
| C2 Convenience | `nasa7_cp(a:&[T;7], t:T) -> R<T>` | Users need J/(mol K) rather than cp/R; existing `nasa7_cp_r` and contrasting dimensional `shomate_cp` motivate this normalisation. | OWN + N; caller coefficients; no table. | O/S/P | core 1–2 + B5 | Preserve signed-result contract and caller range selection; stays THERMO-5. |
| C3 Convenience | `eucken_from_cp(mw:T, cp:T, eta:T) -> R<T>` | Users with ideal-gas cp otherwise derive cv for `eucken_conductivity`; frequent energy/transport workflow inferred from NASA and transport APIs. | OWN + E; no data; cp-cv identity needs permitted source confirmation. | O/S/P | core 1–2 + B5 | Restrict to ideal gas, cp>R; approve identity/source first; stays THERMO-5. |
| C4 Convenience | `wagner_temperature(coef:&[T;4], tc:T, pc:T, p:T, t_lo:T) -> R<T>` | A pressure input should yield saturation temperature as `antoine_temperature` already does; source `spec/vapor.yaml`. | OWN + W; caller coefficients; no data. | O/S/P | core 2 + B5 | Inverse Wagner explicitly excluded by reduced 0.1 scope; still needs uniqueness proof and bounded solver, drafted below; THERMO-5. |
| C5 Convenience | `antoine_pressures(a:T,b:T,c:T,ts:&[T],out:&mut[T]) -> Result<(),Error>` | A caller's temperature grid should avoid repeated setup; frequent tabulation use inferred from scalar Antoine API. | OWN + Antoine (1888), publisher copyright per provenance; no data. | O/S/P | core 2 + B5 (C/wasm buffer design may split) | Decide unequal lengths, first failing index and partial writes without allocation; THERMO-5. |
| S1 Sibling | `dippr_101_temperature(c:&[T;5], y:T, t_lo:T, t_hi:T) -> R<T>` | Users invert a fitted positive property; existing DIPPR101 API and PLAN inverse list. | OWN + D; no data. | O/S/P | core 2 + B5 | DIPPR inverses excluded by reduced scope; reason still holds for arbitrary nonmonotone coefficients; require monotone-domain proof; THERMO-5. |
| S2 Sibling | `nasa7_cp_range(low:&[T;7],high:&[T;7],t_min:T,t_mid:T,t_max:T,t:T) -> R<T>` | Callers with two coefficient bands need consistent boundary selection; PLAN explicitly defers range choice. | OWN + N; caller bands, no data. | O/S/P | core 2 + B5 | Reduced-scope exclusion still holds until boundary/overlap policy is approved; THERMO-5. |
| S3 Sibling | `chung_viscosity(tc:T,vc:T,mw:T,omega:T,dipole:T,association:T,t:T) -> R<T>` | Broader gas transport is a next option after Chapman-Enskog; topic explicitly named in PLAN exclusions. | NEW; paper/version/terms unverified; no data proposed. | O/S/P after research | research 1 + core 2 + B5 | Chung excluded by reduced scope; still justified until equation, units and domain are sourced; THERMO-5. |
| S4 Sibling | `lucas_viscosity(tc:T,pc:T,omega:T,eta_sat:T,t:T,p:T) -> R<T>` | Pressure-dependent viscosity extends the current saturation estimate; PLAN names Lucas as deferred. | NEW; paper/version/terms unverified; caller reference viscosity. | O/S/P after research | research 1 + core 2 + B5 | Lucas reduced-scope reason still holds; choose liquid variant and pressure validity first; THERMO-5. |
| S5 Sibling | `surface_tension_scaled(tc:T,t_ref:T,sigma_ref:T,n:T,t:T) -> R<T>` | Interfacial calculations need surface tension beside density; PLAN explicitly excludes that topic. | NEW for the proposed scaling law; no copied parameters. | O/S/P after research | research 1 + core 1–2 + B5 | Reduced-scope exclusion still holds until method/domain source is approved; THERMO-5. |
| A1 Adjacent | `ideal_mixture_cp(xs:&[T],cps:&[T]) -> R<T>` | Users combine pure-component heat capacities; PLAN's deferred mixture-rules topic supplies the use case. | OWN design; source of thermodynamic mixing assumptions needs review; no data. | O/S/P | research 1 + core 1–2 + B5 | Mixtures excluded by reduced scope; keep that boundary pending composition policy; owner THERMO-5 proposed, catalog allocation unverified. |
| A2 Adjacent | `nasa7_coefficients(name:&str,t:T) -> Result<[T;7],Error>` | Named species remove repeated coefficient entry; PLAN later named-compound API. | DATA, specifically NASA report; table terms/NOTICE need owner check. | O/S/P plus transcription audit | source/table 2+ + core 1–2 + B5 | No-data cut still binding; identifier must also support InChIKey/CID, never CAS; THERMO-5 only after explicit data authorization. |
| A3 Adjacent | `wagner_fit(ts:&[T],ps:&[T],tc:T,pc:T) -> Result<[T;4],Error>` | Callers with measurements need coefficients for `wagner_pressure`; PLAN later own fits motivate this topic. | OWN + W; caller measurements retain caller terms; CoolProp-derived fits fall under DATA. | O/S/P | research 1 + core 2 + B5 | Fitting/conditioning and fixed-workspace policy needed; propose a catalog numerical-fitting crate, exact shelf ID unavailable, no core dependency without approval. |
| A4 Adjacent | `molar_to_mass_cp(cp:T,mw:T) -> R<T>` | Mass-specific inputs connect energy balances to molar NASA output; PLAN later units and current g/mol convention motivate this conversion. | OWN dimensional conversion; no data. | O/S/P | core 1 + B5 | Prefer a catalog units crate; exact shelf ID unavailable; THERMO-5 may document conversion while ownership is decided. |

## Starting work

The drafts specify behavior and future Rust test names; those tests are not present or run in
this docs-only row. New function work first needs an approved module contract and separate
oracle/generator packet: rows cannot modify fixtures, tools or shared test helpers. Generated
invented inputs must cover boundaries, invalid arguments and representability for both types.
Measure k with the float mirror; do not invent tolerance factors or reference values here.
O/S must share no implementation with Rust; reusing a production function is only a P check.
Keep f64 intermediates through the whole convenience operation, with one final conversion to T.
Do not let an intermediate property's representability in T reject a representable final value.
D1.15 upstream inventory and D2.13 constant checks remain unresolved, not inferred from fixtures.

## Validation of this document row

The Node structural check passed: 14 candidates, four proposed YAML files with the same
top-level field set as `spec/vapor.yaml`, proposed status, O/S/P routes and ranked links.
The five documents contain 258 lines. The diff adds only these documents and the separately
mandated worker note. No implementation, spec/ contract or fixture changed.
The full gate was attempted twice with local temporary/cache directories. Both runs reached
the final XLL Wine harness after all earlier stages passed, then Wine failed to create its
server directory on a read-only runtime filesystem. A local runtime override and private
runtime-directory permissions did not resolve it. Gate exit status was 1; GATE GREEN was
not reached. The XLL harness needs rerunning in an environment with writable Wine runtime.

## Ranked list and decisions before implementation

1. **C2 nasa7_cp** — draft `proposed/nasa7_cp.yaml`; approve dimensional name, signed outputs and binding scope.
2. **C1 rackett_density** — draft `proposed/rackett_density.yaml`; approve mass-density units and intermediate-zero handling.
3. **C3 eucken_from_cp** — draft `proposed/eucken_from_cp.yaml`; confirm ideal-gas cp-cv source and strict cp>R domain.
4. **C4 wagner_temperature** — draft `proposed/wagner_temperature.yaml`; approve sufficient monotonicity restriction, solver bound and conditioned tolerance.
5. **S2 nasa7_cp_range** — decide shared boundary ownership, gaps/overlaps and extension to NASA9 before broadening range selection.
6. **C5 antoine_pressures** — decide mutation/error-index contract and buffer bindings before any batch API.
7. **S1 dippr_101_temperature** — decide sufficient monotonic coefficient domain and no-root behavior.
8. **A4 molar_to_mass_cp** — identify and approve the owning catalog units crate and its public units convention.
9. **A1 ideal_mixture_cp** — approve mixture ownership, mole-fraction normalization and ideal-mixture limitation.
10. **S4 lucas_viscosity** — supply permitted original text, licence review and exact liquid/high-pressure variant.
11. **S3 chung_viscosity** — supply permitted original text and decide dilute/dense gas variant and parameter units.
12. **S5 surface_tension_scaled** — choose a sourced scaling equation, valid exponents and critical-point policy.
13. **A3 wagner_fit** — identify the fitting crate and approve conditioning, workspace and caller-data terms.
14. **A2 nasa7_coefficients** — authorize data scope, source version, provenance/NOTICE and named-key design first.
