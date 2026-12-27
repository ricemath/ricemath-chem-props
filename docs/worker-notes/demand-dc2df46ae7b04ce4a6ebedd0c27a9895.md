Starting from the retained base, I will inspect the existing license packaging implementation and review findings.
I will preserve the row scope and leave the task plan and Petri state untouched.
I will make focused changes, then run only the checks for the changed notice, packaging, and test paths.
The NOTICE freshness check and shell syntax check pass; Go NOTICE now matches root bytes.
The npm test first failed because its ignored wasm build artifact was absent, so I am building it offline before rerunning the package test; Go tests are still running.
