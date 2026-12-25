package platesshells_test

import (
	"fmt"

	platesshells "ricemath.com/plates-shells"
)

func ExampleCircularOffcentre() {
	plate, err := platesshells.NewPlate(12.0, 1.0, 0.3)
	if err != nil {
		panic(err)
	}
	v, err := platesshells.CircularOffcentre(plate, platesshells.EdgeClamped, 1.0, 500, 0.5, [2]float64{0.25, 1}, 60)
	if err != nil {
		panic(err)
	}
	fmt.Printf("%.10g\n", v)
	// Output:
	// [3.791773646 28.57013402 10.9257358 -1.143862188]
}
