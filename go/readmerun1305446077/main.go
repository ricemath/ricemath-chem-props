package main

import (
	"errors"
	"fmt"
	"math"

	chemprops "ricemath.com/chem-props"
)

func main() {
	_, err := chemprops.AntoinePressure(math.NaN(), 1500.0, -60.0, 200.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, chemprops.ErrInvalidInput))
	var invalid *chemprops.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument: %s; reason: %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
