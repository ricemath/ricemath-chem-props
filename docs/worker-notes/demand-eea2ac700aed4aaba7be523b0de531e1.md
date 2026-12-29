I will inspect the Ada gate branch, embedded regression, workflow prerequisite check, and Ada docs.
I will change missing gprbuild handling and its regression only, then run focused checks.
I will verify Ada test reporting and preserve all test coverage.
The embedded no-gprbuild Ada regression passes with a PATH lacking gprbuild.
The Ada test runner already emits AUnit totals directly; removed the tee pipe to preserve its exit status.
Next: review the final diff and record focused check results.
