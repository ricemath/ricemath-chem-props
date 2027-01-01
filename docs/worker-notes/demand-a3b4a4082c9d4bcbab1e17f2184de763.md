Review gate scope against the five acceptance criteria.
Add focused Rust regression coverage before changing scope classification.
Keep merge behavior intact; run focused checks only, as required by this packet.
Initial inspection found unknown-path fallback for tests, language tooling and ordinary documentation; regression coverage will exercise selection and retained repository checks.
Added four Rust Given/When/Then regressions. mw-test default selection passed an unsupported collect-only flag to cargo; rerunning the explicitly named target with --full.
