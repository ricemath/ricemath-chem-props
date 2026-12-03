Will read the C interface, existing Rust tests, and gate requirements before editing.
Will add a C99 smoke test covering exported functions, layouts, and complete error details.
Will add the gate step, demonstrate a field-order failure, restore the source, and run the gate.
The launcher owns commits; these notes will record the check count and mutation result.
Read the exported interface, layout assertions, gate, and fixture rules; proceeding with paired type checks and hard-coded ABI offsets independent of the generated header.
