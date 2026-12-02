package chemprops

import "strings"

// Compound holds unitless identifiers; no formula applies. NewCompound checks errors.
type Compound[T Float] struct {
	name, inchikey string
	cid            uint64
}

// IsInchikey checks unitless syntax: 14 uppercase ASCII letters, dash, 10 letters,
// dash, one letter. It checks no check digit and returns no errors.
func IsInchikey(key string) bool {
	if len(key) != 27 {
		return false
	}
	for i := range len(key) {
		if i == 14 || i == 25 {
			if key[i] != '-' {
				return false
			}
		} else if key[i] < 'A' || key[i] > 'Z' {
			return false
		}
	}
	return true
}

// NewCompound preserves name and copies optional identifiers (nil means absent).
// No formula or units apply. InvalidInputError checks name (blank), inchikey
// (syntax), then cid (zero), in that order.
func NewCompound[T Float](name string, inchikey *string, cid *uint64) (Compound[T], error) {
	c := Compound[T]{name: name}
	if strings.TrimSpace(name) == "" {
		return c, &InvalidInputError{Name: "name", Reason: "must not be empty"}
	}
	if inchikey != nil {
		if !IsInchikey(*inchikey) {
			return c, &InvalidInputError{Name: "inchikey", Reason: "is not of the form of a standard InChIKey"}
		}
		c.inchikey = *inchikey
	}
	if cid != nil {
		if *cid == 0 {
			return c, &InvalidInputError{Name: "cid", Reason: "must be greater than 0"}
		}
		c.cid = *cid
	}
	return c, nil
}

// Name returns the original unitless name without calculation or errors.
func (c Compound[T]) Name() string { return c.name }

// Inchikey returns the unitless checked key and whether it was supplied; no formula or errors apply.
func (c Compound[T]) Inchikey() (string, bool) { return c.inchikey, c.inchikey != "" }

// Cid returns the unitless PubChem CID and whether it was supplied; no formula or errors apply.
func (c Compound[T]) Cid() (uint64, bool) { return c.cid, c.cid != 0 }
