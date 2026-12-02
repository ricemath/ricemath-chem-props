package chemprops

import "strings"

// Compound holds a checked name and optional identifiers, all unitless.
// No formula is evaluated; NewCompound reports invalid input.
type Compound[T Float] struct {
 name string
 inchikey string
 cid uint64
 hasKey, hasCID bool
}

// IsInchikey checks the unitless syntax: 14 uppercase ASCII letters, '-',
// 10 uppercase letters, '-', one uppercase letter. It returns no errors and
// checks no check digit; a syntactically valid key need not identify a compound.
func IsInchikey(key string) bool {
 if len(key) != 27 { return false }
 for i := range len(key) {
  if i == 14 || i == 25 {
   if key[i] != '-' { return false }
  } else if key[i] < 'A' || key[i] > 'Z' { return false }
 }
 return true
}

// NewCompound preserves name and copies optional identifier values (nil means
// absent). No formula or physical units apply. InvalidInputError checks name
// (blank), inchikey (syntax), then cid (zero), in that order.
func NewCompound[T Float](name string, inchikey *string, cid *uint64) (Compound[T], error) {
 c := Compound[T]{name: name}
 if strings.TrimFunc(name, rustWhitespace) == "" { return c, &InvalidInputError{Name: "name", Reason: "must not be empty"} }
 if inchikey != nil {
  if !IsInchikey(*inchikey) { return c, &InvalidInputError{Name: "inchikey", Reason: "is not of the form of a standard InChIKey"} }
  c.inchikey, c.hasKey = *inchikey, true
 }
 if cid != nil {
  if *cid == 0 { return c, &InvalidInputError{Name: "cid", Reason: "must be greater than 0"} }
  c.cid, c.hasCID = *cid, true
 }
 return c, nil
}

// Rust trim uses Unicode White_Space; Go strings.TrimSpace also accepts U+FFFD
// only as text, but invalid UTF-8 must remain nonblank as in any valid Rust str.
func rustWhitespace(r rune) bool { return strings.ContainsRune("\t\n\v\f\r \u0085\u00a0\u1680\u2000\u2001\u2002\u2003\u2004\u2005\u2006\u2007\u2008\u2009\u200a\u2028\u2029\u202f\u205f\u3000", r) }

// Name returns the original unitless name without calculation or errors.
func (c Compound[T]) Name() string { return c.name }

// Inchikey returns the unitless checked key and whether it was supplied; no formula or errors apply.
func (c Compound[T]) Inchikey() (string, bool) { return c.inchikey, c.hasKey }

// Cid returns the unitless PubChem CID and whether it was supplied; no formula or errors apply.
func (c Compound[T]) Cid() (uint64, bool) { return c.cid, c.hasCID }
