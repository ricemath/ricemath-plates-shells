//! Each Rust block of the pages that the row writes, as one test (README.md blocks).

use ricemath_plates_shells::Error;

#[test]
fn readme_block_1_centre_deflection_clamped_circular_plate() -> Result<(), Error> {
    use ricemath_plates_shells::{Edge, Plate, circular_uniform};

    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    let [w, _slope, _mr, _mt, _qr] = circular_uniform(&p, Edge::Clamped, 0.5, 1e4, 0.0)?;
    assert!(w > 0.0 && w < 1e-3);
    Ok(())
}

#[test]
fn readme_block_2_errors_invalid_input() {
    use ricemath_plates_shells::{Error, Plate};

    let bad = Plate::new(-1.0_f64, 0.01, 0.3);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "e", .. })));
}

#[test]
fn readme_block_3_f32_sphere_pressure() -> Result<(), Error> {
    use ricemath_plates_shells::sphere_pressure;

    let [n, _] = sphere_pressure(1.0e5_f32, 2.0)?;
    assert!((n - 1.0e5).abs() < 1.0);
    Ok(())
}
