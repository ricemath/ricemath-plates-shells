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
fn circular_guide_block_1_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, circular_uniform};
    use std::io::{Write, stdout};

    // E in N/m^2, h and radius in m, nu dimensionless; pressure in N/m^2.
    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let [w, slope, mr, mt, qr] = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.0)?;
    writeln!(
        stdout(),
        "w={w} m, slope={slope}, Mr={mr}, Mt={mt} N m/m, Qr={qr} N/m"
    )?;

    // Example checks.
    assert!(w > 0.0 && slope == 0.0 && mr.is_finite() && mt.is_finite() && qr == 0.0);
    Ok(())
}

#[test]
fn circular_guide_block_2_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, circular_patch, circular_point};
    use std::io::{Write, stdout};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?; // E: N/m^2; h: m; nu: 1.
    let point = circular_point(&plate, Edge::SimplySupported, 0.5, 1e3, 0.1)?; // a: m; P: N; r: m.
    let patch = circular_patch(&plate, Edge::SimplySupported, 0.5, 1e4, 0.2, 0.0)?; // a, c, r: m; q: N/m^2.
    writeln!(stdout(), "point={point:?}, patch={patch:?}")?;

    // Example checks.
    assert!(point.into_iter().all(f64::is_finite));
    assert!(patch.into_iter().all(f64::is_finite));
    Ok(())
}

#[test]
fn circular_guide_block_3_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Error, Plate, circular_point};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let bad = circular_point(&plate, Edge::Clamped, 0.5, 1e3, 0.0);
    assert!(matches!(bad, Err(Error::InvalidInput { name, .. }) if name == "r"));

    // Example checks.

    Ok(())
}

#[test]
fn annular_guide_block_1_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, annular_uniform};
    use std::io::{Write, stdout};

    // E: N/m^2; h, outer radius a, hole radius b and result radius r: m; q: N/m^2.
    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let [w, slope, mr, mt, qr] = annular_uniform(&plate, Edge::Clamped, 0.5, 0.1, 1e4, 0.1)?;
    writeln!(
        stdout(),
        "w={w} m, slope={slope}, Mr={mr}, Mt={mt} N m/m, Qr={qr} N/m"
    )?;

    // Example checks.
    assert!(w > 0.0 && slope.is_finite() && mr.is_finite() && mt.is_finite() && qr.is_finite());
    Ok(())
}

#[test]
fn annular_guide_block_2_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, annular_inner_load};
    use std::io::{Write, stdout};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?; // E: N/m^2; h: m; nu: 1.
    // Total inner-edge force P = 1e3 N; a = 0.5 m, b = 0.1 m, result at r = 0.3 m.
    let result = annular_inner_load(&plate, Edge::SimplySupported, 0.5, 0.1, 1e3, 0.3)?;
    writeln!(stdout(), "result={result:?}")?;

    // Example checks.
    assert!(result.into_iter().all(f64::is_finite));
    Ok(())
}

#[test]
fn annular_guide_block_3_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Error, Plate, annular_uniform};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let bad = annular_uniform(&plate, Edge::Clamped, 0.5, 0.6, 1e4, 0.5);
    assert!(matches!(bad, Err(Error::InvalidInput { name, .. }) if name == "b"));

    // Example checks.

    Ok(())
}

#[test]
fn rectangular_guide_block_1_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Plate, navier_uniform};
    use std::io::{Write, stdout};

    // E: N/m^2; h: m; nu: 1; plate 1 m by 1 m; pressure 1e4 N/m^2; at its centre.
    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let [w, mx, my, mxy] = navier_uniform(&plate, [1.0, 1.0], 1e4, [0.5, 0.5], 25)?;
    writeln!(stdout(), "w={w} m, Mx={mx}, My={my}, Mxy={mxy} N m/m")?;

    // Example checks.
    assert!(w > 0.0 && mx.is_finite() && my.is_finite() && mxy.is_finite());
    Ok(())
}

#[test]
fn rectangular_guide_block_2_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Plate, levy_clamped, levy_simply_supported};
    use std::io::{Write, stdout};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?; // E: N/m^2; h: m; nu: 1.
    // Same 1 m by 1 m plate and 1e4 N/m^2 pressure; Levy centre is (0.5 m, 0 m).
    let [ss_w, ..] = levy_simply_supported(&plate, [1.0, 1.0], 1e4, [0.5, 0.0], 25)?;
    let [cl_w, ..] = levy_clamped(&plate, [1.0, 1.0], 1e4, [0.5, 0.0], 25)?;
    writeln!(stdout(), "simply supported w={ss_w} m, clamped w={cl_w} m")?;

    // Example checks.
    assert!(cl_w > 0.0 && cl_w < ss_w);
    Ok(())
}

#[test]
fn rectangular_guide_block_3_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Error, Plate, navier_uniform};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let bad = navier_uniform(&plate, [1.0, 1.0], 1e4, [0.5, 0.5], 0);
    assert!(matches!(bad, Err(Error::InvalidInput { name, .. }) if name == "terms"));

    // Example checks.

    Ok(())
}

#[test]
fn shell_guide_block_1_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::cylinder_pressure;
    use std::io::{Write, stdout};

    // Internal pressure in N/m^2 and radius in m.
    let [axial, hoop] = cylinder_pressure(1e6_f64, 0.5)?;
    writeln!(stdout(), "axial={axial} N/m, hoop={hoop} N/m")?;

    // Example checks.
    assert!(axial > 0.0 && hoop.to_bits() == (2.0 * axial).to_bits());
    Ok(())
}

#[test]
fn shell_guide_block_2_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::sphere_pressure;
    use std::io::{Write, stdout};

    // Internal pressure 1e6 N/m^2, radius 0.5 m.
    let [meridian, hoop] = sphere_pressure(1e6_f64, 0.5)?;
    writeln!(stdout(), "meridian={meridian} N/m, hoop={hoop} N/m")?;

    // Example checks.
    assert!(meridian > 0.0 && meridian.to_bits() == hoop.to_bits());
    Ok(())
}

#[test]
fn shell_guide_block_3_example() {
    use ricemath_plates_shells::{Error, sphere_pressure};

    let bad = sphere_pressure(1e6_f64, -0.5);
    assert!(matches!(bad, Err(Error::InvalidInput { name, .. }) if name == "radius"));
}

// Given guide Rust blocks, when tested, then their complete bodies must match the named tests.
#[test]
fn guide_blocks_match_runnable_tests() -> Result<(), Box<dyn core::error::Error>> {
    let source = include_str!("doc_examples.rs");
    for (prefix, page) in [
        (
            "circular",
            include_str!("../docs/guide/circular-plate-deflection-and-moments.md"),
        ),
        (
            "annular",
            include_str!("../docs/guide/annular-plate-deflection-and-moments.md"),
        ),
        (
            "rectangular",
            include_str!("../docs/guide/rectangular-plate-navier-and-levy-series.md"),
        ),
        (
            "shell",
            include_str!("../docs/guide/shell-membrane-forces-under-pressure.md"),
        ),
    ] {
        for (index, section) in page.split("```rust\n").skip(1).enumerate() {
            let block = section.split("```").next().ok_or("missing Rust block")?;
            let name = format!("fn {prefix}_guide_block_{}_", index + 1);
            let body = source
                .split(&name)
                .nth(1)
                .ok_or("missing named example test")?;
            let body = body.split("#[test]").next().ok_or("missing test body")?;
            let block = block.split_whitespace().collect::<Vec<_>>().join(" ");
            let body = body.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                body.contains(&block),
                "{name}: copy the complete guide block into its test"
            );
        }
    }
    Ok(())
}

// Given README task groups, when opening the index, then every group has a linked page.
#[test]
fn readme_task_groups_have_indexed_guides() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let groups = readme
        .split("## What you can compute")
        .nth(1)
        .ok_or("missing README task groups")?
        .split("## Install")
        .next()
        .ok_or("missing README task groups end")?;
    for link in groups.split("](docs/guide/").skip(1) {
        let page = link.split(')').next().ok_or("missing guide link end")?;
        assert!(root.join("docs/guide").join(page).is_file(), "missing {page}");
        assert!(index.contains(&format!("]({page})")), "index omits {page}");
    }
    assert!(index.contains("## Which function do I need?"));
    Ok(())
}
