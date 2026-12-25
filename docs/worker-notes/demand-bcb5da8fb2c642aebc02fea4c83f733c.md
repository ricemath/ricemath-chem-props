Plan: remove task names, 'plan row' and private file names from 4 named lines (docs/python.md, src/compound.rs, src/inverse.rs, src/mixture.rs) and matching copies; add tools/check_user_text.py with self-test; add gate step.
Why: user pages must not show internal work words.
- edited 4 named lines (python.md, compound.rs, inverse.rs, mixture.rs)
- wrote tools/check_user_text.py; running self-test and repo scan
- committed; running focused cargo tests (inverse, mixture) and python check
- focused tests pass (docs_rustdoc, inverse, mixture); check tool passes; done, stopping
