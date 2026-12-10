// Package platesshells calculates the deflection, slope, moments and shears of
// elastic plates, and the membrane forces of thin shells.
//
// The package is a port of the Rust crate ricemath-plates-shells. It is pure Go
// and uses the standard library only. It needs no cgo and no other module.
//
// # Functions
//
// Plate functions cover circular plates under uniform, point and patch loads
// ([CircularUniform], [CircularPoint], [CircularPatch]), annular plates
// ([AnnularUniform], [AnnularInnerLoad]), rectangular plates with series
// ([NavierUniform], [NavierPatch], [NavierPoint], [LevySimplySupported],
// [LevyClamped]) and the edge bending of a long cylinder ([CylinderEdge]).
// Membrane functions give the forces in thin shells under pressure
// ([SpherePressure], [CylinderPressure], [ConePressure], [EllipsoidPressure],
// [TorusPressure]) and in domes and roofs ([SphericalDomeWeight],
// [SphericalDomeSnow], [ConicalRoofWeight]).
//
// # Types
//
// The type set [Float] accepts ~float32 and ~float64. Use [NewPlate] to make a
// [Plate] from Young's modulus, thickness and Poisson's ratio. The [Edge]
// values are [EdgeSimplySupported] and [EdgeClamped]. Use one consistent unit
// system. Angles are in radians.
//
// # Errors
//
// A function returns an array of results and an error. An input that is NaN,
// infinite or outside its domain gives an [InvalidInputError]. Use
// errors.Is with [ErrInvalidInput] to classify the error. Use errors.As with
// *[InvalidInputError] to read the argument name and the reason.
//
// # Examples
//
// See the examples of this package, for example [ExampleCircularUniform] in the
// file example_test.go, and the files README.md and INSTALL.md in this folder.
package platesshells
