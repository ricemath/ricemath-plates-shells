# Worked examples

These examples show three calculations from plate and shell work. Each uses one consistent unit system.

## Check deflection at the centre of a round plate

A steel plate has Young's modulus 210 GPa and thickness 10 mm. A clamped plate has radius 0.5 m and carries pressure 10 kPa.

Rust:

```rust
use ricemath_plates_shells::{Edge, Plate, circular_uniform};

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let [w, _, _, _, _] = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.0)?;
    println!("deflection {w:.6e} m");
    Ok(())
}
```

Python:

```python
import pyrmathplatesshells as plates

plate = plates.Plate(210e9, 0.01, 0.3)
w = plates.circular_uniform(plate, plates.Edge.Clamped, 0.5, 1e4, 0.0)[0]
print(f"deflection {w:.6e} m")
```

Printed result:

```text
deflection 5.078125e-4 m
```

This deflection tells the worker how far the plate centre moves under pressure.

## Find membrane force in a pressurized sphere

A thin spherical tank has radius 0.5 m and internal pressure 1 MPa. The result is force per unit length in the wall.

Rust:

```rust
use ricemath_plates_shells::sphere_pressure;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let [meridian, hoop] = sphere_pressure(1e6_f64, 0.5)?;
    println!("meridian {meridian:.6e} N/m, hoop {hoop:.6e} N/m");
    Ok(())
}
```

Python:

```python
import pyrmathplatesshells as plates

meridian, hoop = plates.sphere_pressure(1e6, 0.5)
print(f"meridian {meridian:.6e} N/m, hoop {hoop:.6e} N/m")
```

Printed result:

```text
meridian 2.500000e5 N/m, hoop 2.500000e5 N/m
```

The equal forces give the tensile load in both directions of the sphere wall.

## Check a roof shell under its own weight

A conical roof has surface weight 2 kPa, a 45 degree half angle, and a 5 m sloping distance from its apex. The angle input uses radians.

Rust:

```rust
use ricemath_plates_shells::conical_roof_weight;

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let [meridian, hoop] = conical_roof_weight(2e3_f64, core::f64::consts::FRAC_PI_4, 5.0)?;
    println!("meridian {meridian:.6e} N/m, hoop {hoop:.6e} N/m");
    Ok(())
}
```

Python:

```python
import math
import pyrmathplatesshells as plates

meridian, hoop = plates.conical_roof_weight(2e3, math.pi / 4, 5.0)
print(f"meridian {meridian:.6e} N/m, hoop {hoop:.6e} N/m")
```

Printed result:

```text
meridian -7.071068e3 N/m, hoop -7.071068e3 N/m
```

Negative resultants show compression in both roof directions.

<!-- user-page -->

