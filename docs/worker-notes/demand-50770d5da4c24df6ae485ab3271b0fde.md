# demand-50770d5da4c24df6ae485ab3271b0fde notes

Plan: replace the stale pypa/gh-action-pypi-publish pin (aef6c9b6...) in .github/workflows/wheels.yml with 7245906f... (# v1.14.3).
Add a gate check that fails on the old pin and on non-40-hex `uses: owner/repo@sha` lines, with a self-test.
Then run tools/gate.sh; last line must be GATE GREEN.
