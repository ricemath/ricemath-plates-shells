# Independent uncertainty for plate series and edge loads

These forms take a `MeasuredPlate<T>` and one `Measured<T>` per real input field.
Edges and the number of series terms stay exact. Results are arrays of `Uncertain<T>`
in the same order and units as the plain function. Inputs are independent:
`sigma_y = sqrt(sum_i (partial_i y * sigma_i)^2)`.

Precision: nominal values come directly from the plain function in the requested
number type and keep its bits. Slopes use f64 central differences, agreeing left and
right estimates and two widths; one-sided slopes apply at domain boundaries.
Unavailable slopes and non-finite deviations return errors. Two-sigma excursions
outside the domain produce a `NearLimit` warning. This is first-order propagation,
not a model for correlations or a bound on truncation of a series.

All eleven names were checked; no earlier form covered their full settings.

The following examples use these imports and helpers. Each example is checked by
the matching `*_load_derivative_and_nominal_bits` test in `tests/uncertainty_rest.rs`.

```rust
use ricemath_plates_shells::{Plate, Edge};
use ricemath_plates_shells::uncertain::Measured;
use ricemath_plates_shells::{annular_edges::*, circular_offcentre::*, cylinder_edge::*, levy::*, levy_edges::*, navier::*};
let exact = Measured::exact;
let u = Plate::new_u(exact(12.0_f64), exact(1.0), exact(0.3)).unwrap();
```

## annular_uniform_edges_u

```rust
let result = annular_uniform_edges_u(&u, [AnnularEdge::Free, AnnularEdge::Clamped], exact(2.0), exact(0.4), Measured::new(3.0, 0.03).unwrap(), exact(0.7)).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## annular_ring_u

```rust
let result = annular_ring_u(&u, [AnnularEdge::Free, AnnularEdge::Clamped], exact(2.0), exact(0.4), Measured::new(3.0, 0.03).unwrap(), exact(1.0), exact(0.7)).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## circular_offcentre_u

```rust
let result = circular_offcentre_u(&u, Edge::Clamped, exact(2.0), Measured::new(3.0, 0.03).unwrap(), exact(0.5), [exact(0.8), exact(0.7)], 12).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## cylinder_edge_u

```rust
let result = cylinder_edge_u(&u, exact(2.0), [Measured::new(3.0, 0.03).unwrap(), exact(0.0)], exact(0.7)).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## levy_simply_supported_u

```rust
let result = levy_simply_supported_u(&u, [exact(2.0), exact(3.0)], Measured::new(3.0, 0.03).unwrap(), [exact(0.7), exact(0.2)], 9).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## levy_clamped_u

```rust
let result = levy_clamped_u(&u, [exact(2.0), exact(3.0)], Measured::new(3.0, 0.03).unwrap(), [exact(0.7), exact(0.2)], 9).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## levy_edges_uniform_u

```rust
let result = levy_edges_uniform_u(&u, [LevyEdge::Clamped, LevyEdge::Free], [exact(2.0), exact(3.0)], Measured::new(3.0, 0.03).unwrap(), [exact(0.7), exact(0.2)], 9).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## levy_edges_hydrostatic_u

```rust
let result = levy_edges_hydrostatic_u(&u, [LevyEdge::Clamped, LevyEdge::Free], [exact(2.0), exact(3.0)], [exact(0.0), Measured::new(1.0, 0.01).unwrap()], [exact(1.0), exact(0.5)], 9).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## levy_edges_point_u

```rust
let result = levy_edges_point_u(&u, [LevyEdge::Clamped, LevyEdge::Free], [exact(2.0), exact(3.0)], Measured::new(3.0, 0.03).unwrap(), [exact(0.9), exact(0.1)], [exact(0.7), exact(0.2)], 9).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## navier_uniform_u

```rust
let result = navier_uniform_u(&u, [exact(2.0), exact(3.0)], Measured::new(3.0, 0.03).unwrap(), [exact(0.7), exact(0.8)], 9).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## navier_patch_u

**Derivation.** Define F as the actual finite partial sum evaluated by `navier_patch`
(including its odd-index convention). For independent perturbations dx_i with zero
mean and variance s_i^2, the linear expansion is dF = sum_i (partial_i F) dx_i.
Independence makes E[dx_i dx_j] = 0 for i != j, hence
Var(dF) = sum_i (partial_i F)^2 s_i^2 for each output field.
Estimate each partial derivative from F(x +/- h) and F(x +/- h/2), with
Richardson combination (4 narrow - wide)/3. Agreement checks reject inconsistent
sides or widths. Accumulate the weighted partials with hypot to avoid squaring
overflow. This derives the propagation of the implemented partial sum; it does
not close the existing source gap of the plain patch coefficient.

```rust
let result = navier_patch_u(&u, [exact(2.0), exact(3.0)], Measured::new(3.0, 0.03).unwrap(), [exact(1.0), exact(1.5), exact(0.4), exact(0.6)], [exact(0.7), exact(0.8)], 9).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## navier_point_u

```rust
let result = navier_point_u(&u, [exact(2.0), exact(3.0)], Measured::new(3.0, 0.03).unwrap(), [exact(0.9), exact(1.1)], [exact(0.7), exact(0.8)], 9).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## Language bindings

The eleven forms on this page belong to the Rust API. Their C, WebAssembly,
Python, Go, Ada, Java, Kotlin, PHP, Swift, Visual Basic, Fortran, COBOL, C#,
Perl, R, MATLAB and Excel bindings require their own task. No binding is added
by this change. The language coverage checks read the unchanged C header or
crate-root export list, so these module functions do not create header gaps.
