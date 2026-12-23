//! The key of a compound: a name, an optional `InChIKey` and an optional `PubChem` CID.
//!
//! Design point G6 (`PLAN.md`). The crate keys a compound by name, `InChIKey` and `PubChem` CID,
//! never by a CAS Registry Number: a public list or search of CAS numbers needs a licence
//! from CAS (`ricemathplan` file 32). The crate holds no compound table; the loader
//! (`crate::loader`) gives a [`Compound`] for each record of a caller file.

use crate::error::{Error, invalid};

/// The number of characters of a standard `InChIKey`.
///
/// ```
/// use ricemath_chem_props::INCHIKEY_LEN;
/// assert_eq!(INCHIKEY_LEN, 27);
/// ```
pub const INCHIKEY_LEN: usize = 27;

/// A checked compound key. The fields borrow the caller's text; nothing is copied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Compound<'a> {
    name: &'a str,
    inchikey: Option<&'a str>,
    cid: Option<u64>,
}

/// Returns true when `key` has the form of a standard `InChIKey`: 14 upper-case letters, `-`,
/// 10 upper-case letters, `-`, 1 upper-case letter. The check digit is not verified.
///
/// # Usage
///
/// Use this predicate to check key syntax without constructing a compound; use
/// [`Compound::new`] to validate a complete compound key. Any string is accepted.
/// Lower-case letters and misplaced hyphens return `false`; a `true` result does
/// not establish that the key identifies a real compound.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::is_inchikey;
/// assert!(is_inchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"));
/// assert!(!is_inchikey("invalid key"));
/// ```
///
/// # How it fits
///
/// [`Compound::new`](#compoundnew) calls it to check an InChIKey. You can call it alone to check text before you build a key. Read about the [InChIKey](https://en.wikipedia.org/wiki/International_Chemical_Identifier).
///
/// # See also
///
/// - [`Compound::new`]: validate the name and optional identifiers together.
/// - [`Compound::inchikey`]: retrieve a previously checked key.
#[must_use]
pub fn is_inchikey(key: &str) -> bool {
    key.len() == INCHIKEY_LEN
        && key.bytes().enumerate().all(|(i, c)| match i {
            14 | 25 => c == b'-',
            _ => c.is_ascii_uppercase(),
        })
}

impl<'a> Compound<'a> {
    /// Makes a checked key.
    ///
    /// # Usage
    ///
    /// Use this constructor to borrow a nonblank name and optional identifiers.
    /// `inchikey`, when present, must pass [`is_inchikey`]; `cid` must be greater
    /// than 0. These identifiers have no physical units. Use [`is_inchikey`] alone
    /// for a syntax check. Pass `None` for a missing CID rather than `Some(0)`;
    /// the name is preserved, including surrounding whitespace.
    ///
    /// # Errors
    ///
    /// [`Error::InvalidInput`], in this order: `name` (empty or only white space), `inchikey`
    /// (not of the form of [`is_inchikey`]), `cid` (0).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_chem_props::Compound;
    /// let c = Compound::new("test liquid", Some("AAAAAAAAAAAAAA-BBBBBBBBBB-N"), Some(1234)).unwrap();
    /// assert_eq!(c.cid(), Some(1234));
    /// assert!(Compound::new(" ", None, None).is_err());
    /// ```
    ///
    /// # How it fits
    ///
    /// It uses [`is_inchikey`] to check the InChIKey. [`parse_record`](crate::parse_record) makes the key for each record of your file. Read about the [PubChem](https://en.wikipedia.org/wiki/PubChem).
    ///
    /// # See also
    ///
    /// - [`is_inchikey`]: check only the identifier syntax.
    /// - [`Self::name`]: retrieve the original name.
    /// - [`Self::inchikey`]: retrieve the optional checked key.
    /// - [`Self::cid`]: retrieve the optional numeric identifier.
    pub fn new(name: &'a str, inchikey: Option<&'a str>, cid: Option<u64>) -> Result<Self, Error> {
        if name.trim().is_empty() {
            return Err(invalid("name", "must not be empty"));
        }
        if inchikey.is_some_and(|k| !is_inchikey(k)) {
            return Err(invalid(
                "inchikey",
                "is not of the form of a standard InChIKey",
            ));
        }
        if cid == Some(0) {
            return Err(invalid("cid", "must be greater than 0"));
        }
        Ok(Self {
            name,
            inchikey,
            cid,
        })
    }

    /// The name, as the caller gave it.
    ///
    /// # Usage
    ///
    /// Use this accessor for the borrowed, nonblank display name supplied to
    /// [`Self::new`]. It takes no additional input and preserves whitespace;
    /// it does not normalize names. Use [`Self::inchikey`] or [`Self::cid`] for
    /// an optional identifier instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_chem_props::Compound;
    /// let compound = Compound::new("test liquid", None, None).unwrap();
    /// assert_eq!(compound.name(), "test liquid");
    /// ```
    ///
    /// # How it fits
    ///
    /// Call [`Compound::new`] first to build the value. Call [`Compound::inchikey`] or [`Compound::cid`] for the other identifiers. Read about the [chemical name](https://en.wikipedia.org/wiki/Chemical_nomenclature).
    ///
    /// # See also
    ///
    /// - [`Self::new`]: validate and borrow the name.
    /// - [`Self::inchikey`]: retrieve the optional text identifier.
    /// - [`Self::cid`]: retrieve the optional numeric identifier.
    #[must_use]
    pub fn name(&self) -> &'a str {
        self.name
    }

    /// The standard `InChIKey`, if given.
    ///
    /// # Usage
    ///
    /// Use this accessor for the optional borrowed key checked by [`Self::new`].
    /// It takes no additional input; `None` means no key was supplied.
    /// A present key has valid syntax, but its check digit is not verified.
    /// Use [`Self::cid`] for the numeric identifier instead.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_chem_props::Compound;
    /// let key = "AAAAAAAAAAAAAA-BBBBBBBBBB-N";
    /// let compound = Compound::new("test liquid", Some(key), None).unwrap();
    /// assert_eq!(compound.inchikey(), Some(key));
    /// ```
    ///
    /// # How it fits
    ///
    /// Call [`Compound::new`] first, which checks the key with [`is_inchikey`]. Read about the [InChIKey](https://en.wikipedia.org/wiki/International_Chemical_Identifier).
    ///
    /// # See also
    ///
    /// - [`is_inchikey`]: check syntax before constructing a compound.
    /// - [`Self::cid`]: retrieve the optional numeric identifier.
    /// - [`Self::name`]: retrieve the caller's name.
    #[must_use]
    pub fn inchikey(&self) -> Option<&'a str> {
        self.inchikey
    }

    /// The `PubChem` compound id (CID), if given.
    ///
    /// # Usage
    ///
    /// Use this accessor for the optional positive, unitless CID supplied to
    /// [`Self::new`]. It takes no additional input; `None` means no CID was
    /// supplied, rather than a CID of 0. Use [`Self::inchikey`] for the text key.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_chem_props::Compound;
    /// let compound = Compound::new("test liquid", None, Some(1234)).unwrap();
    /// assert_eq!(compound.cid(), Some(1234));
    /// ```
    ///
    /// # How it fits
    ///
    /// Call [`Compound::new`] first, which checks that the CID is positive. Read about the [PubChem](https://en.wikipedia.org/wiki/PubChem) compound identifier.
    ///
    /// # See also
    ///
    /// - [`Self::new`]: check that a supplied CID is positive.
    /// - [`Self::inchikey`]: retrieve the optional text identifier.
    /// - [`Self::name`]: retrieve the caller's name.
    #[must_use]
    pub fn cid(&self) -> Option<u64> {
        self.cid
    }
}

#[cfg(test)]
mod tests {
    use super::{Compound, Error, is_inchikey};

    #[test]
    fn inchikey_form() {
        assert!(is_inchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"));
        assert!(!is_inchikey("AAAAAAAAAAAAAA-BBBBBBBBBB"));
        assert!(!is_inchikey("aAAAAAAAAAAAAA-BBBBBBBBBB-N"));
        assert!(!is_inchikey("AAAAAAAAAAAAAAABBBBBBBBBB-N"));
        assert!(!is_inchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-NN"));
    }

    #[test]
    fn checks_in_order() {
        let name = |r: Result<Compound<'_>, Error>| match r {
            Err(Error::InvalidInput { name, .. }) => name,
            _ => "ok",
        };
        assert_eq!(name(Compound::new("x", None, Some(1))), "ok");
        assert_eq!(name(Compound::new("", Some("bad"), Some(0))), "name");
        assert_eq!(name(Compound::new("x", Some("bad"), Some(0))), "inchikey");
        assert_eq!(name(Compound::new("x", None, Some(0))), "cid");
        let c = Compound::new("x", Some("AAAAAAAAAAAAAA-BBBBBBBBBB-N"), None).unwrap();
        assert_eq!(
            (c.name(), c.inchikey(), c.cid()),
            ("x", Some("AAAAAAAAAAAAAA-BBBBBBBBBB-N"), None)
        );
    }
}
