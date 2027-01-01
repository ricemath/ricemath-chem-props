# Exact numbers in Rust

An exact number has no measurement in it: an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant. Round it to
the float type once only. The checker enforces decimal-token exactness and marks;
review must also check the arithmetic rules and the meaning of each mark.

## Arithmetic rule

- a. Write a fraction as two integers and one division in the float type:
  `1.0 / 3.0`, never `0.3333333333333333`.
- b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
- c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
  otherwise multiply by one constant.
- d. An integer exponent uses a product or `powi`; `1/2` uses `sqrt`, `1/3`
  uses `cbrt`; another fixed `p/q` uses `pow` with one constant.
- e. Take mathematical constants from `core::f64::consts` (or `f32`), or write
  one constant with 17 significant digits and its exact formula in a comment.
  A number that a standard defines has all its digits.
- f. Write a power of ten as `1eN`, with nonnegative `N`. Divide instead of
  multiplying by a negative power of ten: `x / 1e7`.
- g. A measured, fitted or chosen number is not exact. Write it as its source
  prints it, with a `cited` mark that cites its documentation.

## Checker and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory tests
and `python3 -I tools/check_exact_numbers.py` for the scope. The gate runs both.
Paths are relative to the repository root; a scope path that is not a file fails.
The checker ignores comments (including nested block comments), strings, raw
strings and character literals. Lifetimes remain code. It checks code before a
line `#[cfg(test)]`. Integers, base-prefixed integer literals, tuple indices,
ranges and integer method calls are not decimal literals.

A decimal token passes without a mark if its decimal value is an integer or its
reduced denominator is a power of two. The test uses rational arithmetic, without
converting the value to a binary float. Underscores and float suffixes do not
change the value.

Marks must start the text of a `//` comment, after optional whitespace:

- `// cited: <source>` covers numbers on that line.
- `// cited-begin: <source>` through `// cited-end` covers a region of measured,
  fitted or chosen numbers with the citation of their documentation.
- `// exact-ok: <reason>` covers only a tolerance or algorithm limit on that
  line, never a formula number.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` covers only a table
  of mathematical constants under rule e. Give the formula or generator.

An opening or single-line mark with no text after its colon fails even if the
line has no number. `// note: cited: x` is not a mark. Unmarked inexact decimals
fail with `<file>:<line>: literal <literal> is not exact; use a fraction or mark`.
The checker does not prove the source or purpose of a marked number; review does.

## Initial scope and deferred files

`tools/exact_scope.txt` contains **14 files**, sorted: every tracked handwritten
`src/**/*.rs` file that passes unchanged. Generated files are excluded (a
`generated` directory or a first comment saying a tool writes the file).
A task that adds a source file with new functions adds its path to the scope.
No existing library number changes in this task.

The other **11 handwritten files** contain **216 refused decimal literals**.
They stay outside the scope for later tasks:

| Source file | Refused literals |
|---|---:|
| `src/constantinou_gani.rs` | 20 |
| `src/density.rs` | 27 |
| `src/float.rs` | 1 |
| `src/joback.rs` | 28 |
| `src/lib.rs` | 1 |
| `src/lydersen.rs` | 8 |
| `src/mixture.rs` | 1 |
| `src/transport.rs` | 57 |
| `src/uncertain.rs` | 2 |
| `src/vapor_cs.rs` | 36 |
| `src/vaporization.rs` | 35 |
