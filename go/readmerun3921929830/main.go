package main

import (
	"fmt"

	chemprops "ricemath.com/chem-props"
)

func main() {
	fmt.Printf("valid key: %t\n", chemprops.IsInchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"))
}
