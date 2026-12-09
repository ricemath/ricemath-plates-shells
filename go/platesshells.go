// Package platesshells is a pure Go port of the Rust crate ricemath-plates-shells of this
// repository. It uses the Go standard library only. The units are those of src/lib.rs.
package platesshells

// Version is the version of the Rust crate that this package ports.
const Version = "0.1.1"

// Float is the set of float types that the functions accept, as the Rust Float trait.
type Float interface{ ~float32 | ~float64 }
