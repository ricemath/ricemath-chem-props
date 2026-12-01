# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source rules, the data rules, the fixture rule, the
one-file-set-per-row rule, the citation rule and the lint standard. They apply to every task here and
override convenience.

Short form: never type a fixture value; read no code of another property library and copy no data
file of the `chemicals` package; embed no property data (all coefficients are caller inputs; never
CRC, Yaws, Poling, Perry's, DIPPR, VDI, NIST WebBook, JANAF or ChemSep values); key compounds by
name, InChIKey and PubChem CID, never by CAS number; write each method from the module doc of your
row; a function row edits only its own module, test and spec files; put a new file in a folder,
never in the repository root; never write a citation locator you did not read; this crate follows
lint standard v1 (`tools/lint/`), no `#[allow]`, no `# noqa`; this repository has no Python tests
(prove each criterion with Rust tests); do not publish or push; keep `tools/gate.sh` green
(`GATE GREEN`).
