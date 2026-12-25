Start: list C _u/_propagate fns vs ada/, add missing overloads.
Adding Measured overloads: lydersen pc/vc, mixture lorentz/berthelot, transport x5; then tests in uncertain_suite.
Batch1 (9 fns) built, reference tests pass (118 rows). Next: batch 2 (acentric, ambrose_walton, lee_kesler, chen, pitzer, riedel, watson, record_eval), limit tests, docs.
Batch2 (8 fns) done, 150 ref rows pass. Remaining: record_eval, limit tests for new fns, docs/ada.md, CHANGELOG.
- 2026-12-25T06:55:50Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, .github/workflows/gate-setup.sh, CHANGELOG.md, README.md, ada/src/ricemath_chem_props-loader.adb, ada/src/ricemath_chem_props-loader.ads, ada/src/ricemath_chem_props-lydersen.adb, ada/src/ricemath_chem_props-lydersen.ads, ada/src/ricemath_chem_props-mixture.adb, ada/src/ricemath_chem_props-mixture.ads, ada/src/ricemath_chem_props-transport.adb, ada/src/ricemath_chem_props-transport.ads.
All 80-ish C fns now have Ada overloads; 36 AUnit tests pass. Next: docs/ada.md, CHANGELOG, uncertainty-scope, gate.
