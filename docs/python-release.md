# Releasing the Python package pyrmathchemprops

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a
`py-v*` tag is pushed. It uses PyPI trusted publishing: there is no token and no secret.

## Release steps

1. Bump `version` in `python/pyproject.toml` (the publish job fails if it differs from the tag).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on main, for example `py-v0.1.0`.
4. The build jobs build the wheels for each platform; the `publish` job uploads them to
   `https://pypi.org/p/pyrmathchemprops`.

The Rust crate tag `v*` does not start this workflow.

## Trusted publisher (set up once on PyPI, before the first tag)

The trusted publisher must exist on PyPI before the first `py-v*` tag is pushed. Its fields:

- PyPI project: `pyrmathchemprops`
- Owner: `ricemath`
- Repository: `ricemath-chem-props`
- Workflow: `wheels.yml`
- Environment: `pypi`
