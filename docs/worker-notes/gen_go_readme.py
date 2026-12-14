import re, subprocess, sys, os, glob
fm = open("docs/pages/functions.md", encoding="utf-8").read()
parts = re.split(r"^### +(.+)$", fm, flags=re.M)
secs = {parts[i].strip().strip("`"): parts[i+1] for i in range(1, len(parts)-1, 2)}


def field(body, name):
    m = re.search(r"\*\*" + name + r":\*\*(.*?)(?=\n\n\*\*|\n\n##|\n---|\Z)", body, re.S)
    return " ".join(m.group(1).split()) if m else ""


sigs = {}
for f in sorted(glob.glob("go/*.go")):
    if f.endswith("_test.go"):
        continue
    for m in re.finditer(r"^func ([A-Z]\w*)(\[T Float\])?\((.*?)\) (\(.*?\)|\w+) \{", open(f).read(), re.M):
        sigs[m.group(1)] = (m.group(2) or "", m.group(3), m.group(4))


def params(argstr):
    out = []
    pending = []
    for part in [p.strip() for p in argstr.split(", ")]:
        bits = part.split(" ", 1)
        if len(bits) == 1:
            pending.append(bits[0])
        else:
            for n in pending + [bits[0]]:
                out.append((n, bits[1]))
            pending = []
    return out


def camel(s):
    p = s.split("_")
    return p[0] + "".join(x.capitalize() for x in p[1:])


def gname(s):
    if s == "Compound::new":
        return "NewCompound"
    return "".join(x[0].upper() + x[1:] for x in s.split("_"))


A = "10.2, 1600.0, -50.0"
W = "[4]float64{-7.5, 1.5, -2.5, -3.0}, 500.0, 4.0e6, 400.0"
N7 = "[7]float64{3.5, 1.2e-3, -4.0e-6, 6.5e-9, -2.9e-12, -14000.0, 3.1}, 300.0"
N9 = "[9]float64{1.0e5, -500.0, 5.0, -1.0e-3, 1.0e-5, -1.0e-8, 1.0e-12, -10000.0, -20.0}, 300.0"
SH = "[8]float64{25.0, 50.0, -10.0, 1.0, -0.1, -250.0, 200.0, -240.0}, 500.0"
EX = {
    "AntoinePressure": A + ", 350.0",
    "AntoineTemperature": A + ", 101325.0",
    "WagnerPressure": W, "Wagner36Pressure": W,
    "LeeKeslerPressure": "500.0, 4.0e6, 0.3, 400.0",
    "AmbroseWaltonPressure": "500.0, 4.0e6, 0.3, 400.0",
    "AcentricFactor": "4.0e6, 3.0e5",
    "LeeKeslerAcentric": "500.0, 4.0e6, 350.0",
    "RackettVolume": "500.0, 4.0e6, 0.27, 300.0",
    "RackettVolumeRef": "500.0, 0.27, 300.0, 1.0e-4, 350.0",
    "CostaldVolume": "500.0, 1.5e-4, 0.3, 300.0",
    "WatsonEnthalpy": "500.0, 350.0, 3.0e4, 0.38, 400.0",
    "PitzerEnthalpy": "500.0, 0.3, 400.0",
    "RiedelEnthalpy": "500.0, 4.0e6, 350.0",
    "ChenEnthalpy": "500.0, 4.0e6, 350.0",
    "Dippr100": "[5]float64{1.0, 0.01, 1.0e-5, 0.0, 0.0}, 300.0",
    "Dippr101": "[5]float64{50.0, -2000.0, -5.0, 1.0e-5, 2.0}, 300.0",
    "Dippr102": "[4]float64{1.0e-6, 0.9, 100.0, 0.0}, 300.0",
    "Dippr104": "[5]float64{0.1, -10.0, 1.0e5, -1.0e12, 1.0e14}, 300.0",
    "Dippr105": "[4]float64{2000.0, 0.27, 500.0, 0.28}, 300.0",
    "Dippr106": "[5]float64{5.0e7, 0.38, 0.0, 0.0, 0.0}, 500.0, 300.0",
    "Dippr107": "[5]float64{3.0e4, 1.0e5, 1500.0, 5.0e4, 700.0}, 300.0",
    "Nasa7CpR": N7, "Nasa7HRt": N7, "Nasa7SR": N7,
    "Nasa9CpR": N9, "Nasa9HRt": N9, "Nasa9SR": N9,
    "ShomateCp": SH, "ShomateEnthalpy": SH, "ShomateEntropy": SH,
    "LetsouStielViscosity": "500.0, 4.0e6, 0.3, 100.0, 300.0",
    "ChapmanEnskogViscosity": "28.0, 3.7, 90.0, 300.0",
    "SatoRiedelConductivity": "500.0, 350.0, 100.0, 300.0",
    "EuckenConductivity": "28.0, 20.8, 1.8e-5",
    "EuckenModifiedConductivity": "28.0, 20.8, 1.8e-5",
    "GroupSum": "[]float64{2.0, 1.0}, []float64{0.0141, 0.0189}",
    "JobackTb": "150.0", "JobackTm": "100.0", "JobackTc": "350.0, 0.4", "JobackPc": "20.0, 0.15",
    "JobackVc": "200.0", "JobackHf": "30.0", "JobackGf": "20.0", "JobackHvap": "25.0", "JobackHfus": "10.0",
    "JobackCp": "[4]float64{50.0, 0.1, -1.0e-4, 1.0e-7}, 300.0",
    "JobackViscosity": "100.0, [2]float64{800.0, 5.0}, 300.0",
    "LydersenTc": "350.0, 0.3", "LydersenPc": "100.0, 0.7", "LydersenVc": "200.0",
    "CgTc": "20.0", "CgPc": "10.0", "CgVc": "5.0", "CgTb": "10.0", "CgTm": "10.0", "CgOmega": "5.0",
}
RECORD = ('record, err := chemprops.ParseRecord[float64]("example;;;vapor_pressure;antoine;270;350;10.2 1600.0 -50.0")\n'
          'if err != nil {\n\tpanic(err)\n}\n')
CUSTOM = {
    "IsInchikey": 'fmt.Println(chemprops.IsInchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"))\nfmt.Println(chemprops.IsInchikey("not a key"))\n',
    "NewCompound": ('key := "AAAAAAAAAAAAAA-BBBBBBBBBB-N"\ncid := uint64(1)\n'
                    'compound, err := chemprops.NewCompound[float64]("example", &key, &cid)\n'
                    'if err != nil {\n\tpanic(err)\n}\ninchikey, _ := compound.Inchikey()\nnumber, _ := compound.Cid()\n'
                    'fmt.Println(compound.Name(), inchikey, number)\n'),
    "ParseRecord": RECORD + 'fmt.Println(record.Compound.Name(), record.Property, record.Form, record.Tmin, record.Tmax)\n',
    "RecordEval": RECORD + 'value, err := chemprops.RecordEval(record, 300.0)\nif err != nil {\n\tpanic(err)\n}\nfmt.Printf("value: %.10g\\n", value)\n',
}


def example_code(g):
    if g in CUSTOM:
        return CUSTOM[g]
    return ("value, err := chemprops.%s(%s)\nif err != nil {\n\tpanic(err)\n}\n"
            'fmt.Printf("value: %%.10g\\n", value)\n') % (g, EX[g])


UNITS = re.compile(r"\bin (K|Pa|m³/mol|J/mol|J/\(mol K\)|g/mol|angstrom|Pa s)\b")
NOUNIT = {"omega", "zra", "n", "atoms", "counts", "coef"}
FIXED = {"name": "string", "inchikey": "*string", "cid": "*uint64", "record": "*Record[T]", "key": "string", "line": "string"}


def input_rows(g, inputs, sig):
    ptypes = dict(params(sig[1])) if sig else {}
    segs = list(re.finditer(r"((?:`\w+`(?:, )?)+): ", inputs))
    rows = []
    for i, m in enumerate(segs):
        end = segs[i+1].start() if i+1 < len(segs) else len(inputs)
        desc = inputs[m.end():end].strip()
        names = re.findall(r"`(\w+)`", m.group(1))
        pm = re.search(r"\(([^()]*(?:`[^`]*`[^()]*)*)\)", desc)
        limits = pm.group(1) if pm else "-"
        meaning = (desc[:pm.start()] + desc[pm.end():]).strip() if pm else desc
        meaning = re.sub(r"\s+\.", ".", meaning)
        if not pm and ". " in desc:
            meaning, limits = desc.split(". ", 1)
            meaning += "."
        um = UNITS.search(desc)
        for n in names:
            gn = camel(n)
            unit = um.group(1) if um else ("none" if (gn in NOUNIT or "no unit" in desc) else "your unit")
            if g == "AcentricFactor" and gn == "psat":
                unit = "unit of `pc`"
            if g in ("ParseRecord", "IsInchikey", "NewCompound"):
                unit = "none"
            if g == "RecordEval":
                unit = "K" if gn == "t" else "none"
            ty = ptypes.get(gn, FIXED.get(gn, "?"))
            rows.append("| `%s` | `%s` | %s | %s | %s |" % (gn, ty, unit, meaning, limits))
    return rows


sections = []
for key in secs:
    g = gname(key)
    body = secs[key]
    sig = sigs.get(g)
    plain = field(body, "In plain words")
    rows = input_rows(g, field(body, "Inputs"), sig)
    result = field(body, "Result")
    fails = field(body, "It fails when")
    method = field(body, "Method")
    calls = {
        "IsInchikey": "`func IsInchikey(key string) bool`",
        "ParseRecord": "`func ParseRecord[T Float](line string) (*Record[T], error)`",
        "RecordEval": "`func RecordEval[T Float](record *Record[T], t T) (T, error)`",
        "NewCompound": "`func NewCompound[T Float](name string, inchikey *string, cid *uint64) (Compound[T], error)`",
    }
    call = calls.get(g) or "`func %s[T Float](%s) (T, error)`" % (g, sig[1])
    rtypes = {
        "IsInchikey": "`bool`",
        "ParseRecord": "`*Record[T]` (nil for an empty line or a comment line). `Record` has the fields `Compound`, `Property`, `Form`, `Tmin`, `Tmax`, `Coefficients` and `Count`.",
        "NewCompound": "`Compound[T]`. Its methods are `Name() string`, `Inchikey() (string, bool)` and `Cid() (uint64, bool)`. The `bool` is false when the identifier is absent.",
    }
    rtype = rtypes.get(g, "`T`")
    prec = "" if g == "IsInchikey" else (" With `float32` arguments, `T` is `float32`: the function computes in `float64` and rounds the result once. "
                                        "With `float64` arguments, `T` is `float64`.")
    if g == "IsInchikey":
        errs = "This function returns no error. It returns false for a text of the wrong form."
    else:
        errs = ("The function returns `*InvalidInputError` (`errors.Is(err, chemprops.ErrInvalidInput)`) for a bad argument, "
                "and `*NoValueError` (`errors.Is(err, chemprops.ErrNoValue)`) when the result has no value. "
                "Cause and correction: " + fails.replace("It fails when", ""))
    code = example_code(g)
    text = "### `%s`\n\n- **In plain words:** %s\n- **Call:** %s.%s\n- **Inputs:**\n\n" % (g, plain, call, prec)
    text += "| Name | Type | Unit | Meaning | Limits |\n|---|---|---|---|---|\n" + "\n".join(rows) + "\n\n"
    text += "- **Result:** %s. %s\n- **Errors:** %s\n- **Example:**\n\n```go\n%s```\n\n```text\n@@OUT@@\n```\n\n- **Method:** %s\n\n" % (rtype, result, errs, code, method)
    sections.append((g, text, code))

prog = 'package main\n\nimport (\n\t"errors"\n\t"fmt"\n\t"math"\n\n\tchemprops "ricemath.com/chem-props"\n)\n\nvar _ = errors.Is\nvar _ = math.Pi\n\n'
for i, (g, _, code) in enumerate(sections):
    prog += "func ex%d() {\n" % i + "".join("\t" + l + "\n" if l else "\n" for l in code.splitlines()) + "}\n\n"
prog += "func main() {\n" + "".join('\tfmt.Println("=== %d")\n\tex%d()\n' % (i, i) for i in range(len(sections))) + "}\n"
os.makedirs("go/zzgen", exist_ok=True)
open("go/zzgen/main.go", "w").write(prog)
res = subprocess.run(["go", "run", "./zzgen"], cwd="go", capture_output=True, text=True)
if res.returncode:
    print(res.stderr[:3000])
    sys.exit(1)
outs = {}
for chunk in res.stdout.split("=== ")[1:]:
    n, _, rest = chunk.partition("\n")
    outs[int(n)] = rest.rstrip("\n")
body = "".join(t.replace("@@OUT@@", outs[i]) for i, (g, t, c) in enumerate(sections))
open("docs/worker-notes/functions_body.md", "w").write(body)
open("docs/worker-notes/index.txt", "w").write("\n".join(g for g, _, _ in sections))
print(len(sections), "sections")
