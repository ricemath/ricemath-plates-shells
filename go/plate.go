package platesshells

// Plate is a thin isotropic plate: Young's modulus E (pressure unit), thickness H (length),
// Poisson's ratio Nu (dimensionless, in (-1, 0.5]) and the flexural rigidity
// D = E H^3 / (12 (1 - Nu^2)). Make it with NewPlate.
type Plate[T Float] struct {
	E, H, Nu, D T
}

// NewPlate makes the plate of Young's modulus e, thickness h and Poisson's ratio nu.
// d = ((e h) h) h / (12 ((1 - nu) (1 + nu))) in this operation order.
// It gives InvalidInputError "e" or "h" when the value is not finite and > 0, "nu" when nu is
// not finite or not in (-1, 0.5], and "h" when d is not finite and > 0 in the type.
func NewPlate[T Float](e, h, nu T) (*Plate[T], error) {
	if err := checkPositive("e", e); err != nil {
		return nil, err
	}
	if err := checkPositive("h", h); err != nil {
		return nil, err
	}
	if !isFinite(nu) || nu <= -1 || nu > 0.5 {
		return nil, &InvalidInputError{Name: "nu", Reason: "must be finite and in (-1, 0.5]"}
	}
	twelve := fromF64[T](12)
	d := e * h * h * h / (twelve * ((1 - nu) * (1 + nu)))
	if !isFinite(d) || d <= 0 {
		return nil, &InvalidInputError{Name: "h", Reason: "the rigidity is not finite and > 0 in the type"}
	}
	return &Plate[T]{E: e, H: h, Nu: nu, D: d}, nil
}

// Edge is the support of a plate edge.
type Edge int

const (
	// EdgeSimplySupported has no deflection and no bending moment at the edge.
	EdgeSimplySupported Edge = iota
	// EdgeClamped has no deflection and no slope at the edge.
	EdgeClamped
)

// String gives the name of the edge.
func (e Edge) String() string {
	switch e {
	case EdgeSimplySupported:
		return "SimplySupported"
	case EdgeClamped:
		return "Clamped"
	}
	return "Edge(unknown)"
}
