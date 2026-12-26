Plan: remove vendor-copy steps; add ricemath-core path dep in python/pyo3/Cargo.toml; gate step builds sdist, unpacks in empty dir, checks vendor/generated/num-core/Cargo.toml in archive.
Why: sdist from python/ cannot be built by users since vendor folder absent from package.
- Kept [patch] (root resolves ricemath-core 0.1.3 via it); added direct path dep; lock updated offline.
- gate: removed SDIST_VENDOR copy, listing requires vendor manifest. Next: run listing + install check on new archive, commit.
