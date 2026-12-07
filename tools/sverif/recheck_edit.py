import sys
p = "docs/sverif/report.md"
L = open(p).read().split("\n")
def rep(prefix, new):
    for i, l in enumerate(L):
        if l.startswith(prefix):
            L[i] = new
            return
    raise SystemExit("missing " + prefix)
rep("Grade C", "Recheck 1, 2026-12-06, base ab46b39. Grade B: F1 closed; F2 and F3 stay open. Skipped checks are not correctness claims.")
rep("| D6.1 |", "| D6.1 | yes | F2 recheck: src/groups.rs group_sum docs state caller-type arithmetic (D45); is_inchikey doc has an example; gate runs the doctests. |")
rep("| D6.2 |", "| D6.2 | yes | F1 closed: src/groups.rs documents index-order accumulation in the caller type T; tests/sverif.rs::group_sum_uses_caller_arithmetic passes without ignore. |")
rep("| D6.3 |", "| D6.3 | no | F2 recheck: Float and GAS_CONSTANT have compiling examples; INCHIKEY_LEN in src/compound.rs has none. |")
rep("| D6.4 |", "| D6.4 | no | F2 recheck: item docs (for example src/vapor.rs) say to stay in the caller fit range; no per-item split of numerical accuracy from physical predictive accuracy was found. |")
rep("| D7.5 |", "| D7.5 | SKIPPED | Recheck: the run-local TMPDIR/XDG_CACHE_HOME form of the gate command could not be run in this session; plain `bash tools/gate.sh` exited 0 with last line GATE GREEN. |")
rep("F1 (C)", "F1 (C), CLOSED: D6.2. Evidence: `cargo test --offline --test sverif` gave 7 passed, 0 failed, 0 ignored; group_sum_uses_caller_arithmetic passes without `#[ignore]`.")
rep("F2 (B)", "F2 (B), OPEN, reduced: D6.3 (INCHIKEY_LEN has no example) and D6.4 (no per-item predictive-accuracy split). D6.1 and D6.2 closed. The density t_ref=tc wording agrees with PLAN.md, spec and tests. No ignored test turns on F2.")
rep("F3 (B)", "F3 (B), OPEN: mpmath cannot be imported (python3 -I fails); the separate sverif environment is outside the allowed directories of this session, so fresh O/S points stay ungenerated and the listed SKIPPED statements stay SKIPPED. Fix rows FIX-3 and FIX-4 merged: argument_edges and source_audit_status pass.")
L[-1:] = ["SVERIF: B 2026-12-06 ab46b39" + "0"*0]
open(p, "w").write("\n".join(L) if L[-1] == "" else "\n".join(L) + "\n")
