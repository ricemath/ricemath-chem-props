import re, json, os, glob
G = "docs/worker-notes/perl_gen/"
BASE = "https://github.com/ricemath/ricemath-chem-props/blob/main/"
outs = json.load(open(G + "outs.json")) if os.path.exists(G + "outs.json") else {}
fm = open("docs/pages/functions.md", encoding="utf-8").read()
old = open(G + "old_perl.md", encoding="utf-8").read()
cp = open("tools/check_pages.py", encoding="utf-8").read()
ns = {}
exec(compile(cp.split("def norm")[0], "x", "exec"), ns)
LANG, FOOT = ns["LANGUAGES_LINE"], ns["FOOTER"]
parts = re.split(r"^### +(.+)$", fm, flags=re.M)
SEC = {parts[i].strip().strip("`"): parts[i + 1] for i in range(1, len(parts) - 1, 2)}


def field(body, name):
    m = re.search(r"\*\*" + name + r":\*\*(.*?)(?=\n\s*\n|\Z)", body, re.S)
    return " ".join(m.group(1).split()) if m else ""


SIG = {}
for f in glob.glob("src/*.rs"):
    for m in re.finditer(r"^pub fn (\w+)(?:<[^>]*>)?\(([^)]*)\)", open(f).read(), re.M):
        ps = []
        for p in re.split(r",\s*(?=\w+:)", m.group(2)):
            n, t = [x.strip() for x in p.split(":", 1)]
            if "[T; " in t:
                ps.append((n, ("A", int(re.search(r"; (\d+)", t).group(1)))))
            elif "[T]" in t:
                ps.append((n, ("V", 0)))
            elif t == "T":
                ps.append((n, ("S", 0)))
            else:
                ps.append((n, ("X", 0)))
        SIG[m.group(1)] = ps
NAMES = re.findall(r"^\| `(\w+)`, `\w+_f32` \|", old, re.M)
assert len(NAMES) == 60, len(NAMES)
EX = {
    "antoine_pressure": "4.5, 1500, -60, 400",
    "antoine_temperature": "4.5, 1500, -60, 1.5",
    "wagner_pressure": "[ -7.5, 1.5, -2.5, -3 ], 600, 5e6, 400",
    "wagner36_pressure": "[ -7.5, 1.5, -2.5, -3 ], 600, 5e6, 400",
    "lee_kesler_pressure": "600, 5e6, 0.25, 400",
    "ambrose_walton_pressure": "600, 5e6, 0.25, 400",
    "acentric_factor": "5e6, 2.5e5",
    "lee_kesler_acentric": "600, 5e6, 400",
    "rackett_volume": "600, 5e6, 0.25, 300",
    "rackett_volume_ref": "600, 0.25, 300, 8e-5, 350",
    "costald_volume": "600, 2.5e-4, 0.25, 300",
    "watson_enthalpy": "600, 350, 30000, 0.38, 400",
    "pitzer_enthalpy": "600, 0.25, 400",
    "riedel_enthalpy": "600, 5e6, 400",
    "chen_enthalpy": "600, 5e6, 400",
    "dippr_100": "[ 1, 0.01, 0, 0, 0 ], 300",
    "dippr_101": "[ 50, -5000, -5, 1e-5, 2 ], 300",
    "dippr_102": "[ 1e-6, 0.5, 100, 0 ], 300",
    "dippr_104": "[ 1, -100, 1e5, -1e7, 1e9 ], 300",
    "dippr_105": "[ 1, 0.3, 600, 0.28 ], 300",
    "dippr_106": "[ 1e5, 0.38, 0, 0, 0 ], 600, 300",
    "dippr_107": "[ 3e4, 1e5, 1500, 5e4, 700 ], 300",
    "nasa7_cp_r": "[ 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300",
    "nasa7_h_rt": "[ 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300",
    "nasa7_s_r": "[ 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300",
    "nasa9_cp_r": "[ 0, 0, 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300",
    "nasa9_h_rt": "[ 0, 0, 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300",
    "nasa9_s_r": "[ 0, 0, 3.5, 1e-3, 0, 0, 0, -1000, 2 ], 300",
    "shomate_cp": "[ 25, 10, 2, -1, 0.1, -200, 200, -5 ], 300",
    "shomate_enthalpy": "[ 25, 10, 2, -1, 0.1, -200, 200, -5 ], 300",
    "shomate_entropy": "[ 25, 10, 2, -1, 0.1, -200, 200, -5 ], 300",
    "letsou_stiel_viscosity": "600, 5e6, 0.25, 100, 300",
    "chapman_enskog_viscosity": "28, 3.7, 90, 300",
    "sato_riedel_conductivity": "600, 400, 100, 300",
    "eucken_conductivity": "28, 20.8, 1.8e-5",
    "eucken_modified_conductivity": "28, 20.8, 1.8e-5",
    "group_sum": "[ 2, 1 ], [ 10, 5 ]",
    "joback_tb": "100", "joback_tm": "50", "joback_tc": "400, 0.5", "joback_pc": "10, 0.02",
    "joback_vc": "100", "joback_hf": "-50", "joback_gf": "-30", "joback_hvap": "10", "joback_hfus": "5",
    "joback_cp": "[ 50, -0.1, 0.0005, -1e-6 ], 300",
    "joback_viscosity": "100, [ 500, -2 ], 300",
    "lydersen_tc": "400, 1", "lydersen_pc": "100, 5", "lydersen_vc": "100",
    "cg_tc": "1.5", "cg_pc": "1.5", "cg_vc": "1.5", "cg_tb": "1.5", "cg_tm": "1.5", "cg_omega": "1.5",
}
RLINE = "example;;;cp J/(mol K);dippr100;200;400;30 0.01 0 0 0"
KEY = "AAAAAAAAAAAAAA-BBBBBBBBBB-N"
FMT = 'printf "%.10f\\n", '
NL = "\n"


def block(marker, code):
    out = outs.get(marker, "PENDING")
    return (f"<!-- example: {marker} -->\n\n```perl example\n{code}\n```\n\n"
            f"Printed result:\n\n```text\n{out}\n```\n")


def use(names):
    return f"use Math::RiceMath::ChemProps qw({names});"


def example(n):
    if n == "is_inchikey":
        return block(n, f'{use(n)}\nprint is_inchikey("{KEY}"), "\\n";')
    if n == "parse_record":
        return block(n, f'{use(n)}\nmy $record = parse_record("{RLINE}");\n'
                     'print join( q{ }, $record->present, $record->form, $record->count, $record->tmin, $record->tmax ), "\\n";')
    if n == "record_eval":
        return block(n, f'{use("parse_record record_eval")}\nmy $record = parse_record("{RLINE}");\n{FMT}record_eval( $record, 300 );')
    return block(n, f"{use(n)}\n{FMT}{n}( {EX[n]} );")


UNITS = ["K", "Pa s", "Pa", "m³/mol", "g/mol", "J/mol", "J/(mol K)", "angstrom"]


def split_inputs(txt):
    items = re.split(r"(?:(?<=\.)|^) ?(?=`\w+`(?:, `\w+`)*:)", txt)
    res = []
    for it in items:
        m = re.match(r"((?:`\w+`(?:, )?)+): (.*)", it.strip(), re.S)
        if m:
            res.append((re.findall(r"\w+", m.group(1)), m.group(2).strip()))
    return res


def type_of(n, a):
    k, c = SIG[n][a][1]
    return {"S": "number", "A": f"arrayref of {c} numbers", "V": "arrayref of numbers"}[k]


def inputs_table(n):
    txt = field(SEC[n], "Inputs")
    names = [p[0] for p in SIG[n]]
    lines = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    seen = {}
    for ids, desc in split_inputs(txt):
        desc = desc.rstrip(".")
        lim = ""
        mm = re.search(r" \(([^()]*(?:\([^()]*\)[^()]*)*)\)", desc)
        if mm:
            lim = mm.group(1)
            desc = (desc[:mm.start()] + desc[mm.end():]).strip()
        unit = "none"
        for u in UNITS:
            if re.search(r"\bin " + re.escape(u) + r"(?![\w/])", desc):
                unit = u
                break
        else:
            if "unit of your" in desc or "same unit" in desc or "unit follows" in lim:
                unit = "unit of your numbers"
        for i in ids:
            seen[i] = (unit, desc, lim)
    for i, nm in enumerate(names):
        unit, desc, lim = seen.get(nm, ("none", "", ""))
        t = "record object" if nm == "record" else "text" if nm in ("line", "key") else type_of(n, i)
        lines.append(f"| `{nm}` | {t} | {unit} | {desc.replace('|', '/')} | {lim.replace('|', '/') or 'see meaning'} |")
    return NL.join("  " + l for l in lines)


def call_line(n):
    names = [p[0] for p in SIG[n]]
    args = ", ".join("$" + x for x in names)
    if n == "parse_record":
        return "`my $record = parse_record($line);`"
    if n == "is_inchikey":
        return "`my $flag = is_inchikey($key);`"
    return f"`my $value = {n}({args});`"


def result_text(n):
    r = field(SEC[n], "Result")
    if n == "parse_record":
        return ("A `Math::RiceMath::ChemProps::FFI::Record` object. An empty line or a line that starts with `#` gives a blank object. "
                "Its fields are `present` (1 for a record, 0 for a blank object), `form` (a code from 0 to 11: Antoine, Wagner25, Wagner36, Dippr100, Dippr101, Dippr102, Dippr104, Dippr105, Dippr106, Dippr107, Nasa7, Shomate), "
                "`count` (how many coefficients), `tmin` and `tmax` (K), and `coefficients` (an arrayref of eight numbers). The object holds numbers only. It does not keep the text of the line or the name of the chemical.")
    if n == "is_inchikey":
        return "An integer: 1 when the text has the form of an InChIKey, 0 when it has not. It does not check that the chemical exists."
    return "A Perl number (a double). " + r


def errors_text(n):
    f = field(SEC[n], "It fails when")
    if n == "is_inchikey":
        return "None. The function gives 0 for a text of the wrong form."
    return ("The call throws an error object (see [Errors](#errors)), usually `Math::RiceMath::ChemProps::Error::InvalidInput`. "
            "Cause: " + f + " Correct the input that the error names in its `field`.")


def section(n):
    s = [f"### `{n}`", ""]
    s.append(f"- **In plain words:** {field(SEC[n], 'In plain words')}")
    if n in ("is_inchikey", "parse_record"):
        s.append(f"- **Call:** {call_line(n)} The twin `{n}_f32` takes the same arguments and gives the same result.")
    else:
        s.append(f"- **Call:** {call_line(n)} The twin `{n}_f32` takes the same arguments, rounds the real inputs to single precision (a C `float`) and returns the result as a Perl number.")
    s.append("- **Inputs:**")
    s.append("")
    s.append(inputs_table(n))
    s.append("")
    s.append(f"- **Result:** {result_text(n)}")
    s.append(f"- **Errors:** {errors_text(n)}")
    s.append("- **Example:**")
    s.append("")
    s.append(NL.join(("  " + l) if l else "" for l in example(n).split(NL)).rstrip())
    s.append("")
    s.append(f"- **Method:** {field(SEC[n], 'Method')}")
    s.append("")
    return NL.join(s)


def between(text, a, b):
    i = text.index(a)
    j = text.index(b, i + len(a))
    return text[i:j]


desc = re.search(r"## In plain words\n\n(.*?)\n\n## ", fm, re.S).group(1)
table = ["| Functions | Arguments in order | Result |", "|---|---|---|"]
for ln in old.splitlines():
    m = re.match(r"^\| `(\w+)`, (`\w+_f32`) \|(.*)$", ln)
    if m:
        table.append(f"| [`{m.group(1)}`](#{m.group(1)}), {m.group(2)} |{m.group(3)}")
why = between(old, "## Why this route", "## Setup").replace("## Why this route", "### Why this route")
setup = between(old, "## Setup", "## API").replace("## Setup", "### Build and library location")
lint = between(old, "## Lint and tests", "## Example").replace("## Lint and tests", "### Lint and tests")
script = between(old, "```perl", "<!-- expected").rstrip()
EXP = "<!-- expected output of perl/examples/example.pl -->"
expected = old[old.index(EXP) + len(EXP):].strip()
quick_result = block("quick-result", use("antoine_pressure") + NL + FMT + "antoine_pressure( 4.5, 1500, -60, 400 );")
quick_error = block("quick-error", NL.join([
    use("antoine_pressure"),
    "my $result = eval { antoine_pressure( 4.5, 1500, -60, 60 ) };",
    "if ( my $error = $@ ) {",
    '    print "Caught ", ref $error, ": ", $error->kind_name, " ", $error->field, "\\n";',
    "}"]))
errors_code = NL.join([
    "my $value = eval { antoine_pressure( 4.5, 1500, -60, 60 ) };",
    "my $error = $@;",
    "if ( ref $error && $error->isa('Math::RiceMath::ChemProps::Error::InvalidInput') ) {",
    '    print "Bad input: ", $error->field, "\\n";',
    "}"])
page = f"""# Math::RiceMath::ChemProps, for Perl

{LANG}

{desc}

This page is for Perl. The module `Math::RiceMath::ChemProps` calls the library through FFI::Platypus. Version 0.1.1 is a source distribution in the `perl/` folder of the repository. It is not on CPAN.

## Install

The module is in this repository. It is in no package registry, so build it from a checkout. You need:

- Perl 5.20 or newer, with the core modules.
- [FFI::Platypus](https://metacpan.org/pod/FFI::Platypus) 2.00 or newer. This is the only module that the library needs beyond Perl itself.
- A Rust toolchain (`cargo`) to build the C library that the module calls.
- Linux or macOS. The default library file is `libricemath_chem_props_capi.so` on Linux and `libricemath_chem_props_capi.dylib` on macOS.

From the root of the checkout, build the C library and run the example:

```sh
cargo build --release -p ricemath-chem-props-capi
perl -Iperl/lib perl/examples/example.pl
```

- `-Iperl/lib` makes the module of the checkout available to Perl.
- The module looks for the library in `target/release/` of the checkout. To use another file, set `RICEMATH_CHEM_PROPS_LIB` to the path of an existing library file before the first call.
- If no library file is found, the first call throws `Math::RiceMath::ChemProps::Error::LibraryNotFound`.
- To install the Perl module itself, run `perl Makefile.PL`, `make` and `make install` in the `perl/` folder. The install does not include the C library. You must build it and set `RICEMATH_CHEM_PROPS_LIB`.

Import only the functions that you need. There are no default exports:

```perl
use Math::RiceMath::ChemProps qw(antoine_pressure dippr_100);
```

The input values on this page are invented. They show how to call a function. They do not describe a real chemical. The library holds no property data: you give all coefficients.

## Quick start

A program that gets a result:

{quick_result}
A program that shows an error. The call gives `t + c` equal to 0, so the function throws. `eval` catches the error object, and `$@` holds it:

{quick_error}
The full script `perl/examples/example.pl` runs five calls and one caught error. Run it with `perl -Iperl/lib perl/examples/example.pl`. This is the complete script:

{script}

{EXP}

{expected}

## Functions

Arguments are positional, in the order of the tables. An array argument is an array reference of exactly the length that the table gives. The two arrays of `group_sum` have equal lengths, may be empty, and hold counts that are not below 0. Each function has a twin with the suffix `_f32` (see [Number types](#number-types)).

Not in this language: Compound::new.

`Compound::new` of the Rust crate has no Perl function. Use `is_inchikey` to check an InChIKey and keep names in your own data.

{NL.join(table)}

{NL.join(section(n) for n in NAMES)}
## Errors

A failed call throws an object. Its class is `Math::RiceMath::ChemProps::Error` or one of its subclasses, all in the namespace `Math::RiceMath::ChemProps::Error::`:

- `InvalidInput`: an input is wrong.
- `NoValue`: the inputs are valid but the result has no value, for example it does not fit the number type.
- `NullPointer`, `Panic` and `UnknownError`: faults of the C library. You should not see them.
- `LibraryNotFound`: no C library file was found.

Catch a call with `eval`. Save `$@` at once, because the next statement can change it. Then test it with `ref` and `isa` before you call a method:

```perl
{errors_code}
```

The error object has these methods:

- `status`: the full status code of the C call.
- `kind` and `kind_name`: the kind as a number and as a word, for example `invalid_input`.
- `position`: the zero-based position of the argument in the call, or -1 when there is none.
- `field`: the name of the input that is wrong, for example `t`.
- `reason`: a short text of what is wrong.
- `expected`, `found`, `index`, `expected_value` and `found_value`: always `undef` for now, because the C library does not set them.
- `message`: a readable text. The object gives the same text when you print it.

`LibraryNotFound` gives `kind_name` and `reason`. Its other fields are `undef`. The binding keeps no shared state of the last error. A wrong count of arguments or a wrong array length can also die with a plain text message, not an object.

## Number types

- Every number is a Perl number. The module passes it to the C library as a double (64 bits). Use a Perl built with double-precision numbers.
- Each function has a twin with the suffix `_f32`. The twin rounds each real input to a single-precision `float` (32 bits), computes, and returns the result as a Perl number. The Rust core computes in double precision and rounds the result to `float`.
- Arrays are array references of exactly the length that the function table gives.
- Text is encoded as UTF-8 before the call.
- `is_inchikey` returns the integer 1 or 0. `parse_record` returns an object that holds doubles.
- `record_eval_f32` rounds only the temperature and the result to `float`.

## Accuracy

The module has no formulas of its own. It calls the same Rust core as the other languages. The project compared the core with an independent check on test inputs. The report is [docs/validation-report.json]({BASE}docs/validation-report.json). A test of the Perl binding runs the same inputs through the module and compares each result with the result of the Rust core. The two give the same numbers, because both use the same function. A `_f32` twin has the error of single precision (about 1 part in 10 million) in its result.

## Release notes

Newest first. This list holds only what a Perl user can see. The full list is in [CHANGELOG.md]({BASE}CHANGELOG.md).

- **Unreleased:** no change for a user after the last release.
- **Perl 0.1.1 (source distribution, no registry):** `Math::RiceMath::ChemProps` is in the `perl/` folder of the repository. It is not on CPAN. It has the {len(NAMES)} functions of this page, each with an `_f32` twin, the error classes, and a documented example.
- **Rust 0.1.1 (2026-12-08):** patch release of the core crate. The functions do not change.
- **Rust 0.1.0 (2026-12-07):** first release of the core crate. All the functions of this page come from it. The library holds no property data.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-chem-props/issues).

## Technical notes

This part is for people who maintain the binding.

{why.strip()}

{setup.strip()}

The C library is described in [the C page]({BASE}docs/c-api.md). Codes and details of the C errors are in [C codes and details]({BASE}docs/c-api.md#codes-and-details). Domains and the order of coefficients are in [the specifications]({BASE}spec/).

{lint.strip()}

The page test `perl/t/20-docs.t` checks that every export is in the function table, that the full script is the block of this page, and that each output line matches. It also runs each block marked `perl example` and compares its output with the block after it. The Rust test `tests/perl_page_examples.rs` replays each example call through the Rust core and compares the result with the page.

{FOOT}"""
page = page.replace("](c-api.md", "](" + BASE + "docs/c-api.md").replace("](../spec/)", "](" + BASE + "spec/)")
page = page.replace("](guide/", "](" + BASE + "docs/guide/")
open("docs/perl.md", "w", encoding="utf-8").write(page)
arms = []
for n in NAMES:
    if n in ("parse_record", "record_eval", "is_inchikey"):
        continue
    args = []
    for i, (nm, (k, c)) in enumerate(SIG[n]):
        args.append(f"s(a, {i})?" if k == "S" else f"&arr::<{c}>(a, {i})?" if k == "A" else f"&v(a, {i})?")
    arms.append(f'        "{n}" => rm::{n}({", ".join(args)}),')
t = open(G + "test_tpl.rs").read().replace("//ARMS", NL.join(arms))
t = t.replace("//NAMES", ", ".join(f'"{n}"' for n in NAMES))
open("tests/perl_page_examples.rs", "w").write(t)
