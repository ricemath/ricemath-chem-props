# Open independent verification findings

Rechecked 2027-01-01 against base f1fa4b2d989ed23c4401bf4967f5c4d99adcfce5.
Grade B: F3 is the only open finding. Recording a limit does not close it.

- F3 (B), D1.15 — upstream API completeness remains unverified. No permitted upstream inventory is available offline; property-library source/tests may not be read. The owner must supply a permitted public API inventory with provenance. Local scope and citation checks cannot establish upstream completeness.
- F3 (B), D2.13 — correlation constants and conversions remain source-unverified. All 25 local spec citations retain read:none and locator:missing; the source folder contains only CI templates. The owner must supply permitted original papers or government reports, and replace textbook-only authority with a permitted source. Do not use prohibited tables or treat O/S agreement as source verification.
- F3 (B), D2.14 — independent route X comparison remains unavailable. Installation metadata inspection finds chemicals, thermo and CoolProp absent; no prohibited implementation was read or run. The owner must supply a provenance-compatible independent comparison route with the same variants, units and coefficients. O/S replay cannot close route X.

Factory validation pending: tools/gate.sh must exit 0 and end with GATE GREEN on the reviewed head. Session instructions prohibit this full run here; focused results are in report.md. This is an execution requirement, separate from the three grade B source limits.

F1, F2 and the repaired F3 edge, fresh-oracle and ctypes items have no follow-up row after independent focused verification. Their command evidence is in report.md.
