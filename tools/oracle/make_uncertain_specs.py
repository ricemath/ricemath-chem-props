"""Write spec/<module>_uncertain.yaml for the _u and _propagate forms (run once from the repo root)."""

import re
from pathlib import Path

MODS = {
    "constantinou_gani": ["cg_tc", "cg_pc", "cg_vc", "cg_tb", "cg_tm", "cg_omega"],
    "density": ["rackett_volume", "rackett_volume_ref", "costald_volume"],
    "joback": ["joback_tb", "joback_tm", "joback_tc", "joback_pc"],
}

TEMPLATE = """# Spec of public functions; checked by tools/check_specs.py.
name: {m}_uncertain
module: {m}
status: implemented
row: CHEMPROPS-UNCERTAIN-02-RUST-U-FUNCTIONS
functions: [{names}]
signatures: |
{sigs}
summary: "the _u and _propagate forms of the {m} functions: numbers with a standard deviation in, value, std_dev and warning out"
fixture: uncertain_reference.tsv {first}
formula: "the formulas of the plain functions; derivatives by hand, checked against mpmath at 50 digits"
range_note: "as the plain functions; a nominal value outside the range is an error; within 2 standard deviations of a limit gives the near_limit warning"
citations:
  - source: "the plain functions of this module (spec/{m}.yaml); no new source"
    locator: "missing"
    read: none
validation:
  - route: O
    what: "mpmath at 50 digits of tools/oracle/uncertain_reference.py, replayed from tests/data/uncertain_reference.tsv"
    test: tests/uncertain_chem.rs
  - route: S
    what: "the _propagate gradient and the _u value agree with the same reference rows"
    test: tests/uncertain_chem.rs
  - route: P
    what: "the value of the _u form has the bits of the plain result; std_dev 0 gives std_dev 0"
    test: tests/uncertain_chem.rs
types: [f32, f64]
"""

for m, fs in MODS.items():
    src = Path(f"src/{m}.rs").read_text()
    names, sigs = [], []
    for f in fs:
        for suf in ("_u", "_propagate"):
            n = f + suf
            names.append(n)
            mm = re.search(r"^pub fn " + n + r"<.*?\{\s*$", src, re.M | re.S)
            sig = " ".join(l.strip() for l in mm.group(0)[:-1].strip().splitlines())
            sig = sig.replace("( ", "(").replace(",)", ")").replace(", )", ")")
            sigs.append("  " + sig)
    Path(f"spec/{m}_uncertain.yaml").write_text(
        TEMPLATE.format(m=m, names=", ".join(names), sigs="\n".join(sigs), first=names[0])
    )
