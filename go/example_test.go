package platesshells_test

import (
	"errors"
	"fmt"

	"github.com/ricemath/ricemath-plates-shells-rust/go"
)

func ExampleCircularUniform() {
	// docs:start
	plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
	if err != nil {
		panic(err)
	}
	v, err := platesshells.CircularUniform(plate, platesshells.EdgeSimplySupported, 1.5, 10000, 0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("CircularUniform [w slope mr mt qr]: %.10g\n", v)
	// docs:end

	// Output:
	// pending
}

func ExampleAnnularUniform() {
	plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
	if err != nil {
		panic(err)
	}
	v, err := platesshells.AnnularUniform(plate, platesshells.EdgeSimplySupported, 1.5, 0.015, 10000, 0.015)
	if err != nil {
		panic(err)
	}
	fmt.Printf("AnnularUniform [w slope mr mt qr]: %.10g\n", v)
	// Output:
	// pending
}

func ExampleCircularPoint() {
	plate, err := platesshells.NewPlate(210e9, 0.02, 0.3)
	if err != nil {
		panic(err)
	}
	v, err := platesshells.CircularPoint(plate, platesshells.EdgeSimplySupported, 1.5, 10000, 1.5e-6)
	if err != nil {
		panic(err)
	}
	fmt.Printf("CircularPoint [w slope mr mt qr]: %.10g\n", v)
	// Output:
	// pending
}

func ExampleSphericalDomeWeight() {
	v, err := platesshells.SphericalDomeWeight(3500.0, 5, 0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("SphericalDomeWeight [meridian hoop]: %.10g\n", v)
	// Output:
	// pending
}

func Example_errors() {
	// docs:start
	// The circular_uniform bad_e row fails while constructing its plate.
	plate, err := platesshells.NewPlate(0.0, 0.02, 0.3)
	if err == nil {
		_, err = platesshells.CircularUniform(plate, platesshells.EdgeSimplySupported, 1.5, 10000, 0.1)
	}
	fmt.Printf("Invalid input: %t\n", errors.Is(err, platesshells.ErrInvalidInput))
	var detail *platesshells.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("Argument: %s; reason: %s\n", detail.Name, detail.Reason)
		fmt.Printf("Error: %s\n", err)
	}
	// docs:end

	// Output:
	// pending
}
