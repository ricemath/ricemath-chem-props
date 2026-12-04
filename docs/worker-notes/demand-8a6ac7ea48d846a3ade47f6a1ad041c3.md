# CHEMPROPS-OWNER-FIX-GATE-HAVE-HELPER-CALLS

Goal: remove every remaining `have X` call from tools/gate.sh. Required tools move into the fail-early prerequisite block and their steps run unconditionally. A check that guards a repository file keeps only the file check. Newly required tools are listed in .github/workflows/gate-prerequisites.mjs when that test lists tools.

Why: CI removed the have() helper (gate tools are required) while later steps still call it, so the base gate dies with `have: command not found`.

Next: read AGENTS.md, PLAN.md, tools/gate.sh, and the workflow prerequisite test.
Found remaining calls: `have clang-tidy`, `have cppcheck`, `have wine`, plus `have_xll` which skipped the mingw compiler and the windows-gnu target. Those tools are installed here. Requiring them up front and running the XLL steps unconditionally.
Next: syntax-check the gate and run the prerequisite tests.
bash -n passed. node --test .github/workflows/gate-prerequisites.mjs: 60 passed, including no have() call and missing mkoctfile, wine, and mingw gcc.
Next: run nice -n 10 tools/gate.sh and confirm the last line is GATE GREEN.
First full gate was killed at the 25 minute tool limit during MATLAB mkoctfile/octave, after every earlier step passed. Builds are cached. Running the gate again.
Second gate reached the wine harness and exited 1: wineserver cannot mkdir /run/user/1000/wine. wine --version works with XDG_RUNTIME_DIR under target/xll/run. Pointing the harness there, then rerunning the harness and the gate.
- 2026-12-04T21:34:12Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md.
- 2026-12-04T21:35:13Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md.
- 2026-12-04T21:36:14Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md.
- 2026-12-04T21:37:14Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md.
- 2026-12-04T21:38:15Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md.
- 2026-12-04T21:39:15Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md.
- 2026-12-04T21:40:16Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md.
- 2026-12-04T21:41:17Z launcher: no commit for 60 s; 514 s elapsed. Files changed so far: docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md.
- 2026-12-04T21:43:20Z launcher: no commit for 60 s; 637 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:44:20Z launcher: no commit for 60 s; 698 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:45:21Z launcher: no commit for 60 s; 759 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:46:22Z launcher: no commit for 60 s; 819 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:47:22Z launcher: no commit for 60 s; 880 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:48:24Z launcher: no commit for 61 s; 942 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:49:56Z launcher: no commit for 61 s; 1034 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:50:57Z launcher: no commit for 60 s; 1095 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:52:00Z launcher: no commit for 61 s; 1157 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:53:01Z launcher: no commit for 60 s; 1218 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:54:33Z launcher: no commit for 60 s; 1310 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:55:33Z launcher: no commit for 60 s; 1371 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
- 2026-12-04T21:56:38Z launcher: no commit for 64 s; 1435 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, docs/worker-notes/demand-8a6ac7ea48d846a3ade47f6a1ad041c3.md, tools/gate.sh.
