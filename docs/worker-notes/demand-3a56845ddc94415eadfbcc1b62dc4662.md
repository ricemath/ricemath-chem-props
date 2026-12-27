Review gate failure comes from sdist packaging, with duplicate or wrongly rooted licence files.
I will inspect repository instructions and the existing packaging helper and workflow state.
I will make the smallest scoped fix for the retained finding and run focused checks only.
Base diff shows wheel and C NOTICE work already present. Failure is sdist built with Python-side copies present.
The packet hint specifies a reusable tools/python/build_sdist.sh wrapper; gate and workflow need to call it.
Focused sdist builds now include each root licence file exactly once and restore Python staging copies.
`bash -n` and `git diff --check` pass. Full gate exceeds session budget; final review checks wrapper call sites and status.
