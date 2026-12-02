package chemprops

import (
	"errors"
	"math"
	"testing"
)

func TestIsInchikeyReplay(t *testing.T) {
	keys := []string{"AAAAAAAAAAAAAA-BBBBBBBBBB-N", "AAAAAAAAAAAAAA-BBBBBBBBBB", "aAAAAAAAAAAAAA-BBBBBBBBBB-N", "AAAAAAAAAAAAAAABBBBBBBBBB-N", "AAAAAAAAAAAAAA-BBBBBBBBBB-NN", "AAAAAAAAAAAAAA-BBBBBBBBBB-é"}
	for i, key := range keys {
		if got := IsInchikey(key); got != (i == 0) {
			t.Errorf("failed rows: IsInchikey(%q) = %v", key, got)
		}
	}
	t.Logf("IsInchikey replay: rows=%d error_rows=0 worst_error=0", len(keys))
}

func TestCompoundChecksInOrder(t *testing.T) {
	key, bad, zero, one := "AAAAAAAAAAAAAA-BBBBBBBBBB-N", "bad", uint64(0), uint64(1)
	for _, tc := range []struct {
		name string
		key  *string
		cid  *uint64
		want string
	}{
		{"x", nil, &one, ""}, {"", &bad, &zero, "name"}, {"x", &bad, &zero, "inchikey"}, {"x", nil, &zero, "cid"}, {"\u0085\u2003", nil, nil, "name"},
	} {
		_, err := NewCompound[float64](tc.name, tc.key, tc.cid)
		var invalid *InvalidInputError
		if tc.want == "" {
			if err != nil {
				t.Fatal(err)
			}
			continue
		}
		if !errors.As(err, &invalid) || !errors.Is(err, ErrInvalidInput) || invalid.Name != tc.want {
			t.Errorf("%q: got %v, want %s", tc.name, err, tc.want)
		}
	}
	c, err := NewCompound[float32](" x ", &key, nil)
	if err != nil {
		t.Fatal(err)
	}
	k, ok := c.Inchikey()
	_, hasCID := c.Cid()
	if c.Name() != " x " || !ok || k != key || hasCID {
		t.Fatal("compound accessors")
	}
	c64, err := NewCompound[float64]("x", nil, &one)
	if err != nil {
		t.Fatal(err)
	}
	one = 2
	cid, present := c64.Cid()
	if cid != 1 || !present {
		t.Fatal("CID must be preserved")
	}
	t.Logf("Compound replay: rows=7 error_rows=4 worst_error=0")
}

func TestReplayFloatHelpers(t *testing.T) {
	type single float32
	if !is32[single]() || is32[float64]() || epsilon[float32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("type constants")
	}
	if mantissaDigits[float32]() != 24 || mantissaDigits[float64]() != 53 || minPositive[float32]() != 0x1p-126 || minPositive[float64]() != 0x1p-1022 {
		t.Fatal("range constants")
	}
	if fromF64[float32](0.1) != float32(0.1) || toF64(float32(0.5)) != 0.5 || !isFinite(1.0) || isFinite(math.NaN()) || isFinite(math.Inf(1)) {
		t.Fatal("conversions and finiteness")
	}
}
