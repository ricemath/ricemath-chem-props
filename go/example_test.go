package chemprops_test

import (
	"errors"
	"fmt"
	"math"

	chemprops "github.com/ricemath/ricemath-chem-props-rust/go"
)

func ExampleIsInchikey() {
	// docs:start
	fmt.Printf("valid key: %t\n", chemprops.IsInchikey("AAAAAAAAAAAAAA-BBBBBBBBBB-N"))
	// docs:end

	// Output:
	// valid key: true
}

func ExampleCgTc() {
	value, err := chemprops.CgTc(20.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("critical temperature: %.10g K\n", value)
	// Output:
	// critical temperature: 542.6109952 K
}

func ExampleGroupSum() {
	// Invented contributions, not property data.
	counts := []float64{2.0, 1.0}
	values := []float64{0.014100000262260437, 0.01889999955892563}
	value, err := chemprops.GroupSum(counts, values)
	if err != nil {
		panic(err)
	}
	fmt.Printf("group sum: %.10g\n", value)
	// Output:
	// group sum: 0.04710000008
}

func ExampleNasa7CpR() {
	// Invented coefficients, not property data.
	a := [7]float64{3.5, 0.0012000000569969416, -3.999999989900971e-06, 6.500000093723202e-09, -2.899999901675998e-12, -14000.0, 3.0999999046325684}
	value, err := chemprops.Nasa7CpR(a, 200.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("cp/R: %.10g\n", value)
	// Output:
	// cp/R: 3.627360013
}

func Example_errors() {
	// docs:start
	_, err := chemprops.AntoinePressure(math.NaN(), 1500.0, -60.0, 200.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, chemprops.ErrInvalidInput))
	var invalid *chemprops.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("argument: %s; reason: %s\n", invalid.Name, invalid.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// argument: a; reason: must be finite
	// error: invalid input a: must be finite
}
