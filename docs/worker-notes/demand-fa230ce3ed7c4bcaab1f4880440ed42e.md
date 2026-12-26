# Worker notes: CHEMPROPS-GITHUB-GATE-RUNS-ONLY-FOR-SHARED-BRANCHES

- Plan: ci.yml trigger and CHANGELOG line are already in place on the branch and match point 1 and 3.
- Review finding 2: .github/workflows/gate-prerequisites.mjs is outside the packet scope (only ci.yml is allowed there). Restore its base version with git checkout from base 14ba6dfedd320ad91d1787b8.
- Consequence: the base assertion `^on: \[push, pull_request\]$` in that script will fail the gate's --check-actions step against the new ci.yml. That needs an owner decision (scope change), so write NEEDS_OWNER.json.
