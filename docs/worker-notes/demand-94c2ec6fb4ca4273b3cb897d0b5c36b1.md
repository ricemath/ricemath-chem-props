Plan: remove vendor-copy steps; add ricemath-core path dep in python/pyo3/Cargo.toml; gate step builds sdist, unpacks in empty dir, checks vendor/generated/num-core/Cargo.toml in archive.
Why: sdist from python/ cannot be built by users since vendor folder absent from package.
- Kept [patch] (root resolves ricemath-core 0.1.3 via it); added direct path dep; lock updated offline.
- gate: removed SDIST_VENDOR copy, listing requires vendor manifest. Next: run listing + install check on new archive, commit.
- 2026-12-26T13:35:52Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-94c2ec6fb4ca4273b3cb897d0b5c36b1.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, tools/gate.sh.
- Done: listing+install check pass on new archive; committed. Final message next.
