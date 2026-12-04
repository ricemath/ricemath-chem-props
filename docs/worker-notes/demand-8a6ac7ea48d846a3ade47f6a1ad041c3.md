# CHEMPROPS-OWNER-FIX-GATE-HAVE-HELPER-CALLS

Goal: remove every remaining `have X` call from tools/gate.sh. Required tools move into the fail-early prerequisite block and their steps run unconditionally. A check that guards a repository file keeps only the file check. Newly required tools are listed in .github/workflows/gate-prerequisites.mjs when that test lists tools.

Why: CI removed the have() helper (gate tools are required) while later steps still call it, so the base gate dies with `have: command not found`.

Next: read AGENTS.md, PLAN.md, tools/gate.sh, and the workflow prerequisite test.
