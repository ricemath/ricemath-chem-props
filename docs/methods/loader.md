# Methods of src/loader.rs

`record_eval_u` and `record_eval_propagate` are same-as entries of `record_eval`.

## parse_record

**What it calculates.** One caller coefficient line `name;inchikey;cid;property;form;tmin;tmax;coefficients` as a `Record` that borrows the line.

**Steps.** (1) An empty line, a line of white space, or a line whose first non-space character is `#` gives `Ok(None)`. (2) The line is split at `;`; other than eight fields gives `invalid("fields")`. (3) Each field is checked in this order: `name` and the optional `inchikey` and `cid` (through `Compound::new`), `form` (a known name), `tmin` (a finite number > 0), `tmax` (finite, > tmin), `coefficients` (white-space separated finite numbers; the count must be the count of the form). Numbers are read with `str::parse::<f64>`. (4) The coefficients go to `coefficients[..count]`; the rest stay 0.

**Range and errors.** Each fault gives `invalid` with the name of the field. No allocation.

**Source.** A definition: the record format is a design of this crate; there is no source.

## record_eval

**What it calculates.** The value of the form of the record at temperature `t`.

**Steps.** (1) `t` positive and in `[tmin, tmax]`, else `invalid("t")`. (2) The function of the form is called with `T = f64` (Antoine, Wagner 25 or 36, DIPPR 100 to 107 without 103, NASA 7, Shomate) with the coefficients of the record. (3) The result passes `value`; errors of the called function pass through.

**Source.** A dispatch helper; the equations are those of the called functions, and their own entries carry their sources.
