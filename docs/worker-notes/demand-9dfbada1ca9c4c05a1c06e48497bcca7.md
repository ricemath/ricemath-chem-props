I will correct the two reported Python lint findings without changing behavior.
I will read the project scope and verification followups before editing.
I will run focused Python lint, formatting and relevant tests; the factory owns the full gate.
The two COM812 failures reproduced before the edit; adding trailing commas and formatting the signature makes Python lint and format checks pass. Next I will run the affected tests and verification suite.
The mw-test wrapper could not select the Python/Rust files correctly (zero collection / unsupported --collect-only); direct focused pytest passed all 78 tests in test_part2.py. The focused Rust verification suite is running.
Finished: both strict Python checks pass; 78 affected Python tests and 13 Rust verification tests pass. Recorded the lint repair in followups and the changelog. Full gate remains with the factory as required; no grade assigned.
