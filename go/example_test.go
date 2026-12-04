package platesshells_test

import (
	"errors"
	"fmt"

	platesshells "github.com/ricemath/ricemath-plates-shells-rust/go"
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
	// CircularUniform [w slope mr mt qr]: [0.02096191406 -0 4640.625 4640.625 -0]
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
	// AnnularUniform [w slope mr mt qr]: [0.02100131112 -0.0009936768632 6.245004514e-13 9274.31739 -0]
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
	// CircularPoint [w slope mr mt qr]: [0.007385784078 -1.131601417e-07 14292.24418 14849.28648 -1061032954]
}

func ExampleSphericalDomeWeight() {
	v, err := platesshells.SphericalDomeWeight(3500.0, 5, 0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("SphericalDomeWeight [meridian hoop]: %.10g\n", v)
	// Output:
	// SphericalDomeWeight [meridian hoop]: [-8750 -8750]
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
	// Invalid input: true
	// Argument: e; reason: must be finite and greater than 0
	// Error: invalid input e: must be finite and greater than 0
}
