//! The key of a compound: a name, an optional `InChIKey` and an optional `PubChem` CID.
//!
//! Design point G6 (`PLAN.md`). The crate keys a compound by name, `InChIKey` and `PubChem` CID,
//! never by a CAS Registry Number: a public list or search of CAS numbers needs a licence
//! from CAS (`ricemathplan` file 32). The crate holds no compound table; the loader
//! (`crate::loader`) gives a [`Compound`] for each record of a caller file.

use crate::error::{Error, invalid};

/// The number of characters of a standard `InChIKey`.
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
    #[must_use]
    pub fn name(&self) -> &'a str {
        self.name
    }

    /// The standard `InChIKey`, if given.
    #[must_use]
    pub fn inchikey(&self) -> Option<&'a str> {
        self.inchikey
    }

    /// The `PubChem` compound id (CID), if given.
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
