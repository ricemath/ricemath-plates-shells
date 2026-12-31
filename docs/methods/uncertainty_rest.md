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

```rust
let result = navier_patch_u(&u, [exact(2.0), exact(3.0)], Measured::new(3.0, 0.03).unwrap(), [exact(1.0), exact(1.5), exact(0.4), exact(0.6)], [exact(0.7), exact(0.8)], 9).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```

## navier_point_u

```rust
let result = navier_point_u(&u, [exact(2.0), exact(3.0)], Measured::new(3.0, 0.03).unwrap(), [exact(0.9), exact(1.1)], [exact(0.7), exact(0.8)], 9).unwrap();
assert!(result.iter().all(|v| v.std_dev.is_finite()));
```
