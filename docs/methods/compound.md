# Methods of src/compound.rs

## is_inchikey

**What it calculates.** `true` when a string has the layout of a standard InChIKey.

**Rule.** The string has 27 bytes. The bytes at the positions 14 and 25 (counting from 0) are `-`. Every other byte is an ASCII upper-case letter. In symbols: 14 letters, `-`, 10 letters, `-`, 1 letter.

**Steps.** The code checks the length, then walks the bytes once with their index and stops at the first byte that breaks the rule.

**Range and errors.** Any UTF-8 string; it never returns an error. The check digit and the hash are not verified: the function checks the layout only.

**Source.** A definition of the layout that this crate accepts. The layout is stated here as the rule above; no specification document was read, so the function claims no more than the rule.

## Compound::new

**What it calculates.** A `Compound` that holds a name, an optional InChIKey and an optional PubChem CID (the crate keys a compound by these, never by a CAS number).

**Steps.** (1) A name that is empty after trimming white space gives `invalid("name")`. (2) A given InChIKey that fails `is_inchikey` gives `invalid("inchikey")`. (3) A CID equal to 0 gives `invalid("cid")`. (4) Otherwise the three fields are stored; the struct borrows the strings.

**Source.** A definition; no external source.

## Compound accessors

`Compound::name`, `Compound::inchikey` and `Compound::cid` return the stored field (the name, the optional key, the optional CID). They have no steps and no error. Definition; no external source.
