//! Each Rust block of the pages that the row writes, as one test (README.md and docs/guide blocks).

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

#[test]
fn circular_guide_block_1_uniform_clamped() -> Result<(), Error> {
    use ricemath_plates_shells::{Edge, Plate, circular_uniform};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let [w, _slope, _mr, _mt, _qr] = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.0)?;
    assert!(w > 0.0 && w < 1e-3);
    Ok(())
}

#[test]
fn circular_guide_block_2_point_and_patch() -> Result<(), Error> {
    use ricemath_plates_shells::{Edge, Plate, circular_patch, circular_point};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let point = circular_point(&plate, Edge::SimplySupported, 0.5, 1.0e3, 0.1)?;
    let patch = circular_patch(&plate, Edge::SimplySupported, 0.5, 1.0e4, 0.2, 0.0)?;
    assert!(point[0] > 0.0 && patch[0] > 0.0);
    Ok(())
}

#[test]
fn circular_guide_block_3_error_nu() {
    use ricemath_plates_shells::{Error, Plate};

    let bad = Plate::new(210e9_f64, 0.01, 0.6);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "nu", .. })));
}

#[test]
fn annular_guide_block_1_uniform_clamped() -> Result<(), Error> {
    use ricemath_plates_shells::{Edge, Plate, annular_uniform};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let [w, _slope, _mr, _mt, _qr] = annular_uniform(&plate, Edge::Clamped, 0.5, 0.1, 1e4, 0.1)?;
    assert!(w > 0.0);
    Ok(())
}

#[test]
fn annular_guide_block_2_inner_load() -> Result<(), Error> {
    use ricemath_plates_shells::{Edge, Plate, annular_inner_load};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let res = annular_inner_load(&plate, Edge::SimplySupported, 0.5, 0.1, 1.0e3, 0.3)?;
    assert!(res[0].is_finite());
    Ok(())
}

#[test]
fn annular_guide_block_3_error_b() -> Result<(), Error> {
    use ricemath_plates_shells::{Edge, Error, Plate, annular_uniform};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let bad = annular_uniform(&plate, Edge::Clamped, 0.5, 0.6, 1e4, 0.5);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "b", .. })));
    Ok(())
}

#[test]
fn rectangular_guide_block_1_navier_centre() -> Result<(), Error> {
    use ricemath_plates_shells::{Plate, navier_uniform};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let [w, _mx, _my, _mxy] = navier_uniform(&plate, [1.0, 1.0], 1e4, [0.5, 0.5], 25)?;
    assert!(w > 0.0);
    Ok(())
}

#[test]
fn rectangular_guide_block_2_levy() -> Result<(), Error> {
    use ricemath_plates_shells::{Plate, levy_clamped, levy_simply_supported};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let ss = levy_simply_supported(&plate, [1.0, 1.0], 1e4, [0.5, 0.0], 25)?;
    let cl = levy_clamped(&plate, [1.0, 1.0], 1e4, [0.5, 0.0], 25)?;
    assert!(cl[0] > 0.0 && cl[0] < ss[0]);
    Ok(())
}

#[test]
fn rectangular_guide_block_3_error_terms() -> Result<(), Error> {
    use ricemath_plates_shells::{Error, Plate, navier_uniform};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let bad = navier_uniform(&plate, [1.0, 1.0], 1e4, [0.5, 0.5], 0);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "terms", .. })));
    Ok(())
}

#[test]
fn shell_guide_block_1_cylinder() -> Result<(), Error> {
    use ricemath_plates_shells::cylinder_pressure;

    let [axial, hoop] = cylinder_pressure(1.0e6_f64, 0.5)?;
    assert!((axial - 2.5e5).abs() < 1e-6 && (hoop - 5.0e5).abs() < 1e-6);
    Ok(())
}

#[test]
fn shell_guide_block_2_sphere() -> Result<(), Error> {
    use ricemath_plates_shells::sphere_pressure;

    let [n, n_again] = sphere_pressure(1.0e6_f64, 0.5)?;
    assert!((n - 2.5e5).abs() < 1e-6 && n == n_again);
    Ok(())
}

#[test]
fn shell_guide_block_3_error_radius() {
    use ricemath_plates_shells::{Error, sphere_pressure};

    let bad = sphere_pressure(1.0e6_f64, -0.5);
    assert!(matches!(bad, Err(Error::InvalidInput { name: "radius", .. })));
}

// Given guide Rust blocks, when tested, then their complete bodies must match the named tests.
#[test]
fn guide_blocks_match_runnable_tests() {
    let source = include_str!("doc_examples.rs");
    for (prefix, page) in [
        ("circular", include_str!("../docs/guide/circular-plate-deflection-and-moments.md")),
        ("annular", include_str!("../docs/guide/annular-plate-deflection-and-moments.md")),
        ("rectangular", include_str!("../docs/guide/rectangular-plate-navier-and-levy-series.md")),
        ("shell", include_str!("../docs/guide/shell-membrane-forces-under-pressure.md")),
    ] {
        for (index, section) in page.split("```rust\n").skip(1).enumerate() {
            let block = section.split("```").next().unwrap();
            let name = format!("fn {prefix}_guide_block_{}_", index + 1);
            let body = source.split(&name).nth(1).unwrap();
            let body = body.split("#[test]").next().unwrap();
            let block = block.split_whitespace().collect::<Vec<_>>().join(" ");
            let body = body.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(body.contains(&block), "{name}: copy the complete guide block into its test");
        }
    }
}
