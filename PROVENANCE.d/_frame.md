# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check. The data
rules are in `PLAN.md` (section "Data rules"; plan file 32 of the owner's plan repository).

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| Papers of the correlations: Antoine (1888), Wagner (1973), Lee and Kesler (1975), Ambrose and Walton (1989), Pitzer et al. (1955), Rackett (1970), Spencer and Danner (1972), Hankinson and Thomson (1979), Letsou and Stiel (1973), Neufeld et al. (1972), Watson (1943), Riedel (1954), Chen (1965), Shomate (1954) | journal papers | publisher copyright | yes (text) | the equations; recalled by the seed author, not read (`read: none`) |
| Joback and Reid (1987), Lydersen (1955), Constantinou and Gani (1994), Constantinou, Gani and O'Connell (1995) | papers, report | publisher copyright; the parameters are facts (file 32) | yes; a table only typed from the original | the equations (recalled, not read); a group table is a later row after the paper is on disk |
| McBride, Zehe and Gordon (2002), NASA/TP-2002-211556 | report | US government work, public use permitted | yes | the 7-term and 9-term forms (recalled, not read); coefficients a later row, with a NOTICE line |
| CoolProp fluid files | any | MIT | yes, when installed in the oracle environment | constants and own fits: a later row; not used in the seed (not in the oracle environment) |
| `chemicals` (Python, MIT) code | any | MIT | no (this seed) | not read, not run, not installed in the oracle environment |
| `chemicals` data files; CRC Handbook; Yaws; Poling, Prausnitz and O'Connell appendix A; Perry's tables; DIPPR 801; VDI Heat Atlas (PPDS); NIST WebBook and JANAF (NIST SRD); ChemSep database | any | not compatible with MIT OR Apache-2.0 (file 32) | no | never embedded, also not in tests; a caller loads such values through the loader |
| Microsoft Excel C API reference (public documentation on Microsoft Learn) | public reference | interoperability facts only; owner-approved 2026-12-04 | no source text read; recalled interface facts | No documentation text, SDK header (`xlcall.h`) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |
| CAS Registry Numbers | - | CAS licence needed for a public list | no | not used; compounds are keyed by name, InChIKey and PubChem CID |
| Wikipedia and Wikidata tables of group contributions or constants | any | CC BY-SA / CC0 copies of book tables | no | not used |
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float mirror of the methods in the generator (tolerance factors) |
<!-- parts -->

Values: mpmath 1.4.1 and numpy 2.5.5 (Python 3.14.4) in the oracle environment of the owner. The
generator computes every reference value from the equations; no value of another library and no
published coefficient is in the fixtures. There is no route X: no independent property library is
in the oracle environment (fluids, ht, gsw, acoustics, miepython and scipy have none of these
correlations; `chemicals`, `thermo` and CoolProp are not installed there), and nothing may be
downloaded. The packages of the oracle environment were not read.

The Rust code is written new from the equations of the stub docs. No upstream code is ported.

Statement: the authors did not read, translate or run the source or tests of any property library
(GPL or other) while writing this repository, did not read the cited papers, reports or books in the
seed session, and copied no data file. Nothing was downloaded.

## Citations by method

The specs record each citation below as `read: none` and `locator: missing`. The equations and constants were recalled. A listed source does not mean that its text was read.

| Group of functions | Spec | Source | Read |
|---|---|---|---|
| Vapor pressure | `spec/vapor.yaml` | Antoine (1888); Wagner (1973) | none |
| Corresponding states | `spec/vapor_cs.yaml` | Lee and Kesler (1975); Ambrose and Walton (1989); Pitzer et al. (1955) | none |
| DIPPR forms | `spec/dippr.yaml` | AIChE DIPPR project 801 equation forms; no coefficient data included | none |
| Ideal-gas polynomials | `spec/nasa.yaml` | McBride, Zehe and Gordon (2002), NASA/TP-2002-211556; Shomate (1954) | none |
| Liquid volume | `spec/density.yaml` | Rackett (1970); Spencer and Danner (1972); Hankinson and Thomson (1979), COSTALD | none |
| Transport | `spec/transport.yaml` | Letsou and Stiel (1973); Neufeld, Janzen and Aziz (1972); Sato-Riedel and Eucken relations via recalled textbook literature of Reid, Prausnitz and Poling | none |
| Vaporization | `spec/vaporization.yaml` | Watson (1943); Pitzer et al. (1955); Riedel (1954); Chen (1965) | none |
| Joback | `spec/joback.yaml` | Joback and Reid (1987) | none |
| Lydersen | `spec/lydersen.yaml` | Lydersen (1955) | none |
| Constantinou-Gani | `spec/constantinou_gani.yaml` | Constantinou and Gani (1994); Constantinou, Gani and O'Connell (1995) | none |
| Group sums | `spec/groups.yaml` | The group-contribution principle attributed to Joback-Reid, Lydersen and Constantinou-Gani | none |
| Record loader | `spec/loader.yaml` | The own record format of the crate; no external source | not applicable |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
