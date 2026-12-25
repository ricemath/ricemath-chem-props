"""Write docs/ada.md from the Ada specs table, docs/pages/functions.md and docs/go.md.

Usage: python3 -I tools/gen_ada_doc.py. Standard library only.
"""

import importlib.util
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BASE = "https://github.com/ricemath/ricemath-chem-props/blob/main/"
OLD_ADA = f"[Ada (under construction)]({BASE}docs/pages/under-construction.md#ada)"
NEW_ADA = f"[Ada]({BASE}docs/ada.md)"

# Unit | Ada name | parameters (name:type;...) | result type
TABLE = """
Vapor|Antoine_Pressure|A,B,C,T:Real|Result
Vapor|Antoine_Temperature|A,B,C,P:Real|Result
Vapor|Wagner_Pressure|Coef:Coefficients_4;Tc,Pc,T:Real|Result
Vapor|Wagner36_Pressure|Coef:Coefficients_4;Tc,Pc,T:Real|Result
Vapor_Cs|Lee_Kesler_Pressure|Tc,Pc,Omega,T:Real|Result
Vapor_Cs|Ambrose_Walton_Pressure|Tc,Pc,Omega,T:Real|Result
Vapor_Cs|Acentric_Factor|Pc,Psat:Real|Result
Vapor_Cs|Lee_Kesler_Acentric|Tc,Pc,Tb:Real|Result
Vaporization|Watson_Enthalpy|Tc,T_Ref,H_Ref,Exponent,T:Real|Result
Vaporization|Pitzer_Enthalpy|Tc,Omega,T:Real|Result
Vaporization|Riedel_Enthalpy|Tc,Pc,Tb:Real|Result
Vaporization|Chen_Enthalpy|Tc,Pc,Tb:Real|Result
Dippr|Dippr_100|C:Coefficients_5;T:Real|Result
Dippr|Dippr_101|C:Coefficients_5;T:Real|Result
Dippr|Dippr_102|C:Coefficients_4;T:Real|Result
Dippr|Dippr_104|C:Coefficients_5;T:Real|Result
Dippr|Dippr_105|C:Coefficients_4;T:Real|Result
Dippr|Dippr_106|C:Coefficients_5;Tc,T:Real|Result
Dippr|Dippr_107|C:Coefficients_5;T:Real|Result
Nasa|Nasa7_Cp_R|A:Coefficients_7;T:Real|Result
Nasa|Nasa7_H_Rt|A:Coefficients_7;T:Real|Result
Nasa|Nasa7_S_R|A:Coefficients_7;T:Real|Result
Nasa|Nasa9_Cp_R|A:Coefficients_9;T:Real|Result
Nasa|Nasa9_H_Rt|A:Coefficients_9;T:Real|Result
Nasa|Nasa9_S_R|A:Coefficients_9;T:Real|Result
Nasa|Shomate_Cp|C:Coefficients_8;T:Real|Result
Nasa|Shomate_Enthalpy|C:Coefficients_8;T:Real|Result
Nasa|Shomate_Entropy|C:Coefficients_8;T:Real|Result
Joback|Joback_Tb|Sum:Real|Result
Joback|Joback_Tm|Sum:Real|Result
Joback|Joback_Tc|Tb,Sum:Real|Result
Joback|Joback_Pc|Atoms,Sum:Real|Result
Joback|Joback_Vc|Sum:Real|Result
Joback|Joback_Hf|Sum:Real|Result
Joback|Joback_Gf|Sum:Real|Result
Joback|Joback_Hvap|Sum:Real|Result
Joback|Joback_Hfus|Sum:Real|Result
Joback|Joback_Cp|Sums:Heat_Sums;T:Real|Result
Joback|Joback_Viscosity|Mw:Real;Sums:Viscosity_Sums;T:Real|Result
Transport|Letsou_Stiel_Viscosity|Tc,Pc,Omega,Mw,T:Real|Result
Transport|Chapman_Enskog_Viscosity|Mw,Sigma,Eps_K,T:Real|Result
Transport|Sato_Riedel_Conductivity|Tc,Tb,Mw,T:Real|Result
Transport|Eucken_Conductivity|Mw,Cv,Eta:Real|Result
Transport|Eucken_Modified_Conductivity|Mw,Cv,Eta:Real|Result
Density|Rackett_Volume|Tc,Pc,Zra,T:Real|Result
Density|Rackett_Volume_Ref|Tc,Zra,T_Ref,V_Ref,T:Real|Result
Density|Costald_Volume|Tc,V_Star,Omega,T:Real|Result
Lydersen|Lydersen_Tc|Tb,Sum:Real|Result
Lydersen|Lydersen_Pc|Mw,Sum:Real|Result
Lydersen|Lydersen_Vc|Sum:Real|Result
Constantinou_Gani|Cg_Tc|Sum:Real|Result
Constantinou_Gani|Cg_Pc|Sum:Real|Result
Constantinou_Gani|Cg_Vc|Sum:Real|Result
Constantinou_Gani|Cg_Tb|Sum:Real|Result
Constantinou_Gani|Cg_Tm|Sum:Real|Result
Constantinou_Gani|Cg_Omega|Sum:Real|Result
Groups|Group_Sum|Counts,Values:Contributions|Result
Loader|Parse_Record|Text:String|Parse_Result
Loader|Record_Eval|Rec:Line_Record;T:Real|Result
Compound|Is_Inchikey|Key:String|Boolean
Compound|New_Compound|Name:String;Inchikey:String;Has_Inchikey:Boolean;Cid:Optional_Cid|Result
"""

HEADINGS = {
    "Vapor": "Vapor pressure from your coefficients",
    "Vapor_Cs": "Vapor pressure and acentric factor from critical data",
    "Vaporization": "Enthalpy of vaporization",
    "Dippr": "DIPPR equations",
    "Nasa": "NASA and Shomate polynomials",
    "Joback": "Joback group methods",
    "Transport": "Viscosity and thermal conductivity",
    "Density": "Liquid molar volume",
    "Lydersen": "Lydersen critical constants",
    "Constantinou_Gani": "Constantinou-Gani group methods",
    "Groups": "Group sums",
    "Loader": "Coefficient records",
    "Compound": "Compound keys",
}

COMPOUND_NOTE = (
    "A compound key has a name, an optional InChIKey and an optional PubChem CID. "
    "Use `Is_Ok (R)` to test the result of `New_Compound`. `Value (R)` gives the key "
    "and `Error_Of (R)` gives the error. These access functions read a key: `Name (C)`, "
    "`Has_Key (C)`, `Inchikey (C)` and `Cid (C)`. They do not fail."
)

NOT_HERE = (
    "Not in this language: batch_kernel, dippr_100_batch, nasa7_cp_r_batch, "
    "shomate_cp_batch."
)


def rust_sections() -> dict:
    """Read the Rust sections of functions.md."""
    text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    parts = re.split(r"^### +(.+)$", text, flags=re.MULTILINE)
    out = {}
    for i in range(1, len(parts) - 1, 2):
        body = parts[i + 1]
        fields = {}
        for name in ("In plain words", "Inputs", "Result", "It fails when", "Method"):
            m = re.search(r"\*\*" + name + r":\*\*(.*?)(?:\n\s*\n|$)", body, re.DOTALL)
            fields[name] = " ".join(m.group(1).split()) if m else ""
        out[parts[i].strip().strip("`")] = fields
    return out


def go_units() -> dict:
    """Read the unit text of each function from go.md."""
    out = {}
    for line in (ROOT / "docs/go.md").read_text(encoding="utf-8").splitlines():
        m = re.match(r"\| `([a-z0-9_]+)` \| `\w+` \| (.*) \|$", line)
        if m:
            out[m.group(1)] = m.group(2)
    return out


def params(spec: str) -> list:
    """Split a parameter spec into name and type pairs."""
    result = []
    for group in spec.split(";"):
        names, kind = group.split(":")
        result += [(n, kind) for n in names.split(",")]
    return result


def section(row: str, rust: dict, units: dict) -> str:
    """Write the document section of one function."""
    unit, name, spec, ret = row.split("|")
    key = name.lower()
    info = rust.get(key) or rust["Compound::new"]
    plist = params(spec)
    args = ", ".join(n for n, _ in plist)
    kinds = "; ".join("`" + ", ".join(n for n, k in plist if k == kd) + "`: `" + kd + "`"
                      for kd in dict.fromkeys(k for _, k in plist))
    prefix = "Ricemath_Chem_Props.Compound" if unit == "Compound" else unit
    if unit == "Compound":
        call = f"{prefix}.{name} ({args})"
        decl = f"R : constant {'Boolean' if ret == 'Boolean' else prefix + '.Result'} := {call};"
        where = f"The package `{prefix}` is not generic."
    else:
        call = f"{unit}.{name} ({args})"
        rtype = f"{unit}.{ret}"
        decl = f"R : constant {rtype} := {call};"
        where = f"Generic package `Ricemath_Chem_Props.{unit}`, instantiated as `{unit}`."
    unit_text = units.get(key, "no unit")
    fail = info["It fails when"]
    out = [f"### {name}", "", f"**In plain words:** {info['In plain words']}", ""]
    out += [f"**Call:** `{call}`. {where} Parameters: {kinds}.", ""]
    out += [f"**Inputs:** {info['Inputs']}", ""]
    out += [f"**Units:** {unit_text}. A temperature is in K unless the inputs name your unit.", ""]
    out += [f"**Result:** {info['Result']}", ""]
    errs = ("The call does not raise an exception. " if unit != "Compound" else "")
    out += [(f"**Errors:** {errs}{fail} The `Err.Kind` is `Invalid_Input` for a bad input "
            "and `No_Value` for a result that is not a value."), ""]
    out += [f"**Formula:** {info['Method']}", ""]
    out += ["**Example:**", "", "```ada", decl, "```", ""]
    if name == "Is_Inchikey":
        out += [COMPOUND_NOTE, ""]
    return "\n".join(out)


def measured_examples(tail: str) -> list[str]:
    """One plain call and one measured call for each Measured overload of ada/src."""
    out = [
        "### Plain and measured calls of each function", "",
        ("Each function below has a plain call and a call with measured numbers. The names "
         "`A` and `MA` stand for your own values: a `Real` and a `U.Measured`. The measured "
         "call gives a `U.Propagated`."), "",
    ]
    seen = set()
    pat = re.compile(r"function\s+(\w+)\s*\(([^)]*U\.Measured[^)]*)\)", re.DOTALL)
    for spec in sorted((ROOT / "ada/src").glob("*.ads")):
        unit = "_".join(w.title() for w in spec.stem.split("-")[-1].split("_"))
        for name, params in pat.findall(spec.read_text(encoding="utf-8")):
            snake = name.lower()
            if snake in seen or f"### {snake}_u\n" in tail:
                continue
            seen.add(snake)
            plain, meas = [], []
            for group in params.split(";"):
                names, _, typ = group.partition(":")
                names = [n.strip() for n in names.split(",")]
                if names == ["R"]:
                    continue
                for n in names:
                    plain.append(n)
                    meas.append("M" + n if "U.Measured" in typ else n)
            out += [
                f"### {snake}_u", "",
                (f"**In plain words:** The same calculation as [`{snake}`](#{snake}), for "
                 f"{'a temperature that comes' if snake == 'record_eval' else 'numbers that come'} "
                 "with an uncertainty."), "", "**Example:**", "", "```ada",
                f"Plain : constant {unit}.Result := {unit}.{name} ({', '.join(plain)});",
                f"Meas  : constant {unit}.U.Propagated := {unit}.{name} ({', '.join(meas)});",
                "```", "",
                f"### {snake}_propagate", "",
                (f"**In plain words:** The lower-level form of [`{snake}_u`](#{snake}_u). "
                 "It takes arrays and gives the gradient too."), "",
                ("**Call:** the same overload with its last argument `R`; the gradient is "
                 "`Gradient` of the result."), "",
            ]
    return out


def main() -> None:
    """Write docs/ada.md."""
    rust, units = rust_sections(), go_units()
    rows = TABLE.strip().splitlines()
    example_src = (ROOT / "ada/examples/chem_example.adb").read_text(encoding="utf-8")
    sys_path = ROOT / "tools"
    spec = importlib.util.spec_from_file_location("check_pages", sys_path / "check_pages.py")
    cp = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(cp)
    out = (ROOT / "ada/examples/expected_output.txt").read_text(encoding="utf-8")
    doc = [
        "# Ada chemprops", "", cp.LANGUAGES_LINE.replace(OLD_ADA, NEW_ADA), "",
        "## What it does", "",
        ("This library works out the properties of one pure chemical, such as how hard it pushes "
        "out of a liquid or how much heat it takes to warm it. You give it the numbers of a "
        "correlation. It gives back one number or an error. The Ada package has the same "
        "functions as the Rust crate. It holds no property data. All coefficients are inputs "
        "that you supply."), "",
        "## Install", "",
        ("The crate is not in the Alire index yet. Make a copy of this repository, then add the "
        "crate from the copy. Use the crate name of `ada/alire.toml` and the path of the `ada` "
        "folder of your copy:"), "", "```sh",
        "alr with ricemath_chem_props --use=<path of the copy>/ada", "```", "",
        "Or build from the copy with GNAT and `gprbuild`, with the project file in `ada/`:", "",
        "```sh", "gprbuild -P ada/ricemath_chem_props.gpr", "```", "",
        "Use Ada 2022. The tests need AUnit.", "",
        "## Use", "",
        ("Each unit is a generic package with one formal type, `Real`. Use `Float` or "
        "`Long_Float`. Instantiate the unit that you need:"), "", "```ada",
        "with Ricemath_Chem_Props.Vapor;", "",
        "package Vapor is new Ricemath_Chem_Props.Vapor (Long_Float);", "```", "",
        ("A function returns a `Result` record. When `R.Ok` is true, the number is `R.Item`. "
        "Else `R.Err` holds the error, and `Message (R.Err)` gives its text. The error kind "
        "is `Invalid_Input` (a bad input, with its name) or `No_Value` (the result is not a "
        "value). No function raises an exception for bad input."), "",
        "## Example", "",
        ("The program is in `ada/examples/`. It uses three functions and one error case. "
        "The inputs are invented test numbers, not data of a real liquid."), "",
        "```ada example-source", example_src.rstrip("\n"), "```", "",
        "It prints:", "", "```text example-output", out.rstrip("\n"), "```", "",
        "Build and run it:", "", "```sh",
        "gprbuild -P ada/ricemath_chem_props.gpr -XRICEMATH_ADA_MODE=examples", "```", "",
        "## Functions", "", NOT_HERE, "",
    ]
    current = None
    for row in rows:
        unit = row.split("|")[0]
        if unit != current:
            current = unit
            doc += [f"<!-- {HEADINGS[unit]} -->", ""]
        doc.append(section(row, rust, units))
    tail = (ROOT / "tools/ada_page_tail.md").read_text(encoding="utf-8")
    doc += tail.splitlines()
    doc += ["", *measured_examples(tail)]
    doc += [
        "## Release notes", "",
        ("Version 0.1.1: the first release of the Ada port. It has the public functions of "
        "the Rust crate, except the batch functions."), "",
        "## Licence", "", "MIT or Apache-2.0, at your option.", "",
        cp.FOOTER.rstrip("\n"), "",
    ]
    (ROOT / "docs/ada.md").write_text("\n".join(doc), encoding="utf-8")
    for path in ROOT.glob("**/*.md"):
        if "target" in path.parts or ".git" in path.parts or path.name == "ada.md":
            continue
        text = path.read_text(encoding="utf-8")
        if OLD_ADA in text:
            path.write_text(text.replace(OLD_ADA, NEW_ADA), encoding="utf-8")
    uc = ROOT / "docs/pages/under-construction.md"
    text = uc.read_text(encoding="utf-8")
    text = re.sub(r'<a id="ada"></a>\n\n## Ada\n\n[^\n]*\n\n', "", text)
    uc.write_text(text, encoding="utf-8")


main()
