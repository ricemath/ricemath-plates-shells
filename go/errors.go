package platesshells

import "errors"

// ErrInvalidInput is the sentinel of every InvalidInputError.
var ErrInvalidInput = errors.New("invalid input")

// InvalidInputError says that an input is not valid: NaN, infinite, or outside its domain.
type InvalidInputError struct {
	// Name is the name of the argument.
	Name string
	// Reason says what is wrong.
	Reason string
}

// Error gives the text of the Rust Display of Error::InvalidInput.
func (e *InvalidInputError) Error() string {
	return "invalid input " + e.Name + ": " + e.Reason
}

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool {
	return target == ErrInvalidInput
}
