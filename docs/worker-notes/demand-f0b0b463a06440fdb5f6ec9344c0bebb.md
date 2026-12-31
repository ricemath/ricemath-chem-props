I will inspect the number form generator, current lists, and relevant tests.
I will identify the missing completeness or user documentation changes within scope.
Then I will edit only those artifacts and run focused checks rather than the full gate.
Found the missing batch list and made it complete, then regenerated the joined index and tightened its gate check.
The first test build exposed generated batch forms that were not re-exported at the crate root; added those form exports and fixed the new test import.
Focused Rust tests now pass; next I will run formatting, lint checks, and the packaged-crate test.
