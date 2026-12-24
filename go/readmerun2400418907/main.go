package main

import (
	"fmt"

	chemprops "ricemath.com/chem-props"
)

func main() {
	pressure, err := chemprops.AntoinePressure(10.2, 1600.0, -50.0, 350.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("value: %.10g\n", pressure)
}
