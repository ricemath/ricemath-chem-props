# Assistant function catalog

`functions.json` describes the 74 plain public functions of `pyrmathchemprops`.
The package contains the same bytes in `pyrmathchemprops/assistant.json`; use
`importlib.resources.files("pyrmathchemprops").joinpath("assistant.json")` to read it.
The function names are sorted. Precision and uncertainty forms belong to the plain
function's `forms` list when the Python package exposes them as separate functions.

Summaries, input meanings and result units follow [the function pages](../pages/functions.md),
`spec/`, and the method pages linked by `docs/bibliography/functions.d/`.
A `source` is the existing bibliography work key, `derivation`, or `definition`.
It does not assert that an original publication was read: the bibliography retains
its source-reading status and missing-citation records.

The examples use invented caller coefficients, group sums and identifiers, not
measured chemical data. Units that depend on coefficients or a caller-selected
scale are stated as such. `1` means a pure number; text has no physical unit.
NASA outputs are ratios, and Shomate enthalpy is in kJ/mol rather than J/mol.
A loader record is represented by its numeric fields; its coefficient units depend
on the chosen form. A parsed blank or comment line has `present = 0`.

`whole_task` identifies calls that answer a property or validation question.
Group summation and parsing supply inputs for later calls. The catalog lists the
Python API; Rust-only batch and uncertainty entry points are not extra entries.

The 39 questions in `questions.tsv` cover all 11 groups. Each line contains a
plain-language question, a tab, and its expected function. The checker requires
that function in the first three word-search results. Improve summaries or aliases
when search misses a question.

Run from the repository root after building the C library:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathchemprops --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathchemprops --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathchemprops
node tests/assistant.mjs
```

`--write` executes every example and updates both catalog copies. Review the
results against the function pages before accepting them. Ordinary checks never
rewrite results. The self-test removes a function, corrupts an example and asks an
unanswerable question; each fault must be reported. The supplied word-search
weights and numeric comparison tolerance are unchanged.

The gate also runs `node tests/assistant.mjs` with the installed wheel's Python.
This opens the resource from that installation, outside the checkout, and checks
its bytes against the documentation. `tools/gate.d/70-assistant.sh` uses the Python
steps' compiled C library and their installed wheel environment.
