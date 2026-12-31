I will resolve the retained gate prerequisite regression failures within the packet scope.
I will inspect the gate and its focused tests, preserving early named failures for missing tools.
I will run focused tests and affected gate steps; the full gate is reserved for factory validation.
The current base already drops Python build/maturin module requirements and joins lint baselines; the Excel regression still slices the newly moved global setup and runs it from stdin. I am isolating that test to the Excel step.
