//! Runnable README and guide examples, task coverage and repository link checks.

use core::cell::RefCell;

thread_local! {
    static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };
}

// Each README example prints with `println!`. This macro keeps the text, so a test can compare it with the README.
macro_rules! println {
    ($($arg:tt)*) => {
        PRINTED.with(|p| {
            let mut p = p.borrow_mut();
            p.push_str(&format!($($arg)*));
            p.push('\n');
        })
    };
}

// The printed result that the README shows after its n-th Rust block (n counts from 1).
fn readme_output(n: usize) -> Result<String, Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    let section = readme
        .split("```rust\n")
        .nth(n)
        .ok_or("missing README Rust block")?;
    let (_, after) = section
        .split_once("```text\n")
        .ok_or("missing printed result")?;
    let text = after.split("```").next().ok_or("missing result end")?;
    Ok(text.to_string())
}

fn printed() -> String {
    PRINTED.with(|p| p.borrow().clone())
}

#[test]
fn readme_block_1_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, circular_uniform};

    fn main() -> Result<(), Box<dyn core::error::Error>> {
        // Steel plate: E = 210e9 N/m^2, h = 0.01 m, nu = 0.3.
        let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
        // Clamped edge, radius 0.5 m, pressure 1e4 N/m^2, result at r =
        // 0.25 m.
        let [w, slope, mr, mt, qr] = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.25)?;
        println!("deflection {w:.6e}");
        println!("slope {slope:.6e}");
        println!("radial moment {mr:.6e}");
        println!("tangential moment {mt:.6e}");
        println!("shear force {qr:.6e}");
        Ok(())
    }
    main()?;
    let want = readme_output(1)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 1");
    Ok(())
}

#[test]
fn readme_block_2_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::Plate;

    fn main() {
        // The thickness is 0. This is not allowed.
        match Plate::new(210e9_f64, 0.0, 0.3) {
            Ok(plate) => println!("rigidity {}", plate.d),
            Err(error) => println!("{error}"),
        }
    }
    main();
    let want = readme_output(2)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 2");
    Ok(())
}

#[test]
fn readme_block_3_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::Plate;

    // Steel: E = 210e9 N/m^2, h = 0.01 m, nu = 0.3.
    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    println!("{:.6e}", p.d);
    let want = readme_output(3)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 3");
    Ok(())
}

#[test]
fn readme_block_4_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, circular_uniform};

    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    // Radius 0.5 m, pressure 1e4 N/m^2, result at r = 0.25 m.
    let r = circular_uniform(&p, Edge::Clamped, 0.5, 1e4, 0.25)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(4)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 4");
    Ok(())
}

#[test]
fn readme_block_5_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, circular_point};

    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    // Radius 0.5 m, force 2000 N at the centre, result at r = 0.25 m.
    let r = circular_point(&p, Edge::SimplySupported, 0.5, 2e3, 0.25)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(5)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 5");
    Ok(())
}

#[test]
fn readme_block_6_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, circular_patch};

    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    // Radius 0.5 m, pressure 1e4 N/m^2 on a disk of radius 0.2 m, result at
    // r = 0.1 m.
    let r = circular_patch(&p, Edge::Clamped, 0.5, 1e4, 0.2, 0.1)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(6)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 6");
    Ok(())
}

#[test]
fn readme_block_7_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, annular_uniform};

    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    // Outer radius 0.5 m, inner radius 0.1 m, pressure 1e4 N/m^2, result at
    // r = 0.3 m.
    let r = annular_uniform(&p, Edge::SimplySupported, 0.5, 0.1, 1e4, 0.3)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(7)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 7");
    Ok(())
}

#[test]
fn readme_block_8_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, annular_inner_load};

    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    // Outer radius 0.5 m, inner radius 0.1 m, total force 1000 N, result at
    // r = 0.3 m.
    let r = annular_inner_load(&p, Edge::Clamped, 0.5, 0.1, 1e3, 0.3)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(8)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 8");
    Ok(())
}

#[test]
fn readme_block_9_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Plate, navier_uniform};

    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    // Plate 1.0 m by 0.8 m, pressure 1e4 N/m^2, result at x = 0.3 m, y =
    // 0.2 m, 25 terms.
    let r = navier_uniform(&p, [1.0, 0.8], 1e4, [0.3, 0.2], 25)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(9)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 9");
    Ok(())
}

#[test]
#[rustfmt::skip]
fn readme_block_10_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Plate, navier_patch};

    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    // Patch 0.2 m by 0.2 m centred at (0.5, 0.4); result at x = 0.3 m, y =
    // 0.2 m, 25 terms.
    let r = navier_patch(
        &p,
        [1.0, 0.8],
        1e4,
        [0.5, 0.4, 0.2, 0.2],
        [0.3, 0.2],
        25,
    )?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(10)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 10");
    Ok(())
}

#[test]
fn readme_block_11_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Plate, navier_point};

    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    // Force 1000 N at the centre; result at x = 0.3 m, y = 0.2 m, 25 terms.
    let r = navier_point(&p, [1.0, 0.8], 1e3, [0.5, 0.4], [0.3, 0.2], 25)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(11)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 11");
    Ok(())
}

#[test]
fn readme_block_12_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Plate, levy_simply_supported};

    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    // x runs from 0 to a; y runs from -b/2 to b/2. Result at the centre, 10
    // terms.
    let r = levy_simply_supported(&p, [1.0, 0.8], 1e4, [0.3, 0.1], 10)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(12)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 12");
    Ok(())
}

#[test]
fn readme_block_13_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Plate, levy_clamped};

    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    // The edges y = -0.4 m and y = 0.4 m are clamped. Result at the centre,
    // 10 terms.
    let r = levy_clamped(&p, [1.0, 0.8], 1e4, [0.3, 0.1], 10)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(13)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 13");
    Ok(())
}

#[test]
fn readme_block_14_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::sphere_pressure;

    // Pressure 1e6 N/m^2, radius 0.5 m.
    let r = sphere_pressure(1e6_f64, 0.5)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(14)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 14");
    Ok(())
}

#[test]
fn readme_block_15_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::cylinder_pressure;

    // Pressure 1e6 N/m^2, radius 0.5 m.
    let r = cylinder_pressure(1e6_f64, 0.5)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(15)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 15");
    Ok(())
}

#[test]
fn readme_block_16_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::cone_pressure;

    // Pressure 1e5 N/m^2, half angle 0.5 rad, ring radius 1.0 m.
    let r = cone_pressure(1e5_f64, 0.5, 1.0)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(16)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 16");
    Ok(())
}

#[test]
fn readme_block_17_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::ellipsoid_pressure;

    // Pressure 1e5 N/m^2, a = 1.0 m, b = 0.5 m, phi = 1.0 rad.
    let r = ellipsoid_pressure(1e5_f64, 1.0, 0.5, 1.0)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(17)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 17");
    Ok(())
}

#[test]
fn readme_block_18_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::torus_pressure;

    // Pressure 1e5 N/m^2, tube radius 0.2 m, ring radius 1.0 m, phi = 1.0
    // rad.
    let r = torus_pressure(1e5_f64, 0.2, 1.0, 1.0)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(18)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 18");
    Ok(())
}

#[test]
fn readme_block_19_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::spherical_dome_weight;

    // Weight 2e3 N/m^2, radius 5 m, 0.7 rad from the top.
    let r = spherical_dome_weight(2e3_f64, 5.0, 0.7)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(19)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 19");
    Ok(())
}

#[test]
fn readme_block_20_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::spherical_dome_snow;

    // Snow 1e3 N/m^2 on the plan area, radius 5 m, 0.7 rad from the top.
    let r = spherical_dome_snow(1e3_f64, 5.0, 0.7)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(20)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 20");
    Ok(())
}

#[test]
fn readme_block_21_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::conical_roof_weight;

    // Weight 2e3 N/m^2, half angle 0.6 rad, 5 m from the tip.
    let r = conical_roof_weight(2e3_f64, 0.6, 5.0)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(21)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 21");
    Ok(())
}

#[test]
fn readme_block_22_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Plate, cylinder_edge};

    // Steel wall 0.01 m thick; radius 1.0 m; edge moment 100 N m/m, edge
    // shear 0.
    let p = Plate::new(210e9_f64, 0.01, 0.3)?;
    let r = cylinder_edge(&p, 1.0, [100.0, 0.0], 0.05)?;
    for v in r {
        println!("{v:.6e}");
    }
    let want = readme_output(22)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 22");
    Ok(())
}

#[test]
fn readme_block_23_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Error, Plate};

    fn main() {
        let bad = Plate::new(-1.0_f64, 0.01, 0.3);
        assert!(matches!(bad, Err(Error::InvalidInput { name: "e", .. })));
        println!("the error names the input e");
    }
    main();
    let want = readme_output(23)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 23");
    Ok(())
}

#[test]
fn readme_block_24_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::sphere_pressure;

    fn main() -> Result<(), Box<dyn core::error::Error>> {
        // The type of the inputs selects the type of the result: f32 here.
        let [n, _] = sphere_pressure(1.0e5_f32, 2.0)?;
        println!("{n:.1}");
        Ok(())
    }
    main()?;
    let want = readme_output(24)?;
    assert_eq!(printed().trim_end(), want.trim_end(), "block 24");
    Ok(())
}

#[test]
fn dome_and_conical_roof_forces_under_weight_and_snow_block_1_example()
-> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{spherical_dome_snow, spherical_dome_weight};

    // Loads in N/m^2, radius in m, angle from the crown in radians.
    let radius = 5.0_f64;
    let phi = core::f64::consts::FRAC_PI_4;
    let [weight_meridian, weight_hoop] = spherical_dome_weight(2e3, radius, phi)?; // Per shell surface area.
    let [snow_meridian, snow_hoop] = spherical_dome_snow(1e3, radius, phi)?; // Per horizontal projected area.
    let meridian = weight_meridian + snow_meridian;
    let hoop = weight_hoop + snow_hoop;
    assert!(meridian < 0.0 && hoop.is_finite());
    Ok(())
}

#[test]
fn dome_and_conical_roof_forces_under_weight_and_snow_block_2_example()
-> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::conical_roof_weight;

    // Weight per shell area in N/m^2; half-angle from the axis in radians;
    // distance from the apex along the sloping generator in m.
    let [meridian, hoop] = conical_roof_weight(2e3_f64, core::f64::consts::FRAC_PI_4, 5.0)?;
    assert!(meridian < 0.0 && hoop < 0.0);
    // The apex is accepted and carries zero resultants in this formula.
    let apex = conical_roof_weight(2e3_f64, core::f64::consts::FRAC_PI_4, 0.0)?;
    assert!(apex.into_iter().all(|n| n == 0.0));
    Ok(())
}

#[test]
fn dome_and_conical_roof_forces_under_weight_and_snow_block_3_example()
-> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Error, spherical_dome_snow, spherical_dome_weight};

    let [meridian, hoop] = spherical_dome_snow(1e3_f64, 5.0, core::f64::consts::FRAC_PI_2)?;
    assert!(meridian < 0.0 && hoop > 0.0);
    let bad_snow = spherical_dome_snow(1e3_f64, 5.0, core::f64::consts::PI);
    assert!(matches!(
        bad_snow,
        Err(Error::InvalidInput { name: "phi", .. })
    ));
    let bad_weight = spherical_dome_weight(2e3_f64, 5.0, core::f64::consts::PI);
    assert!(matches!(
        bad_weight,
        Err(Error::InvalidInput { name: "phi", .. })
    ));
    Ok(())
}

#[test]
fn long_cylinder_edge_bending_block_1_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Plate, cylinder_edge};

    // E in N/m^2, wall thickness in m, Poisson's ratio dimensionless.
    let wall = Plate::new(210e9_f64, 0.01, 0.3)?;
    let radius = 1.0; // m
    let loads = [100.0, -200.0]; // Moment in N m/m, shear in N/m of circumference.
    let [w, slope, mx, qx] = cylinder_edge(&wall, radius, loads, 0.0)?;
    assert!(w.is_finite() && slope.is_finite());
    let [m0, q0] = loads;
    assert!((mx - m0).abs() < 1e-10 && (qx - q0).abs() < 1e-10);
    // x is axial distance in m from that same loaded edge.
    let inside = cylinder_edge(&wall, radius, loads, 0.5)?;
    assert!(inside.into_iter().all(f64::is_finite));
    Ok(())
}

#[test]
fn long_cylinder_edge_bending_block_2_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Error, Plate, cylinder_edge};

    let wall = Plate::new(210e9_f64, 0.01, 0.3)?;
    let bad_distance = cylinder_edge(&wall, 1.0, [100.0, -200.0], -0.5);
    assert!(matches!(
        bad_distance,
        Err(Error::InvalidInput { name: "x", .. })
    ));
    let bad_load = cylinder_edge(&wall, 1.0, [f64::NAN, -200.0], 0.0);
    assert!(matches!(
        bad_load,
        Err(Error::InvalidInput { name: "m0", .. })
    ));
    Ok(())
}

#[test]
fn circular_plate_deflection_and_moments_block_1_example() -> Result<(), Box<dyn core::error::Error>>
{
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
fn circular_plate_deflection_and_moments_block_2_example() -> Result<(), Box<dyn core::error::Error>>
{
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
fn circular_plate_deflection_and_moments_block_3_example() -> Result<(), Box<dyn core::error::Error>>
{
    use ricemath_plates_shells::{Edge, Error, Plate, circular_point};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let bad = circular_point(&plate, Edge::Clamped, 0.5, 1e3, 0.0);
    assert!(matches!(bad, Err(Error::InvalidInput { name, .. }) if name == "r"));

    // Example checks.

    Ok(())
}

#[test]
fn annular_plate_deflection_and_moments_block_1_example() -> Result<(), Box<dyn core::error::Error>>
{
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
fn annular_plate_deflection_and_moments_block_2_example() -> Result<(), Box<dyn core::error::Error>>
{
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
fn annular_plate_deflection_and_moments_block_3_example() -> Result<(), Box<dyn core::error::Error>>
{
    use ricemath_plates_shells::{Edge, Error, Plate, annular_uniform};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let bad = annular_uniform(&plate, Edge::Clamped, 0.5, 0.6, 1e4, 0.5);
    assert!(matches!(bad, Err(Error::InvalidInput { name, .. }) if name == "b"));

    // Example checks.

    Ok(())
}

#[test]
fn rectangular_plate_navier_and_levy_series_block_1_example()
-> Result<(), Box<dyn core::error::Error>> {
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
fn rectangular_plate_navier_and_levy_series_block_2_example()
-> Result<(), Box<dyn core::error::Error>> {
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
fn rectangular_plate_navier_and_levy_series_block_3_example()
-> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Error, Plate, navier_uniform};

    let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
    let bad = navier_uniform(&plate, [1.0, 1.0], 1e4, [0.5, 0.5], 0);
    assert!(matches!(bad, Err(Error::InvalidInput { name, .. }) if name == "terms"));

    // Example checks.

    Ok(())
}

#[test]
fn shell_membrane_forces_under_pressure_block_1_example() -> Result<(), Box<dyn core::error::Error>>
{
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
fn shell_membrane_forces_under_pressure_block_2_example() -> Result<(), Box<dyn core::error::Error>>
{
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
fn shell_membrane_forces_under_pressure_block_3_example() {
    use ricemath_plates_shells::{Error, sphere_pressure};

    let bad = sphere_pressure(1e6_f64, -0.5);
    assert!(matches!(bad, Err(Error::InvalidInput { name, .. }) if name == "radius"));
}

// Given README task groups, when opening the index, then every group has a linked page.
#[test]
fn readme_task_groups_have_indexed_guides() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let groups = readme
        .split("Guides with more detail:")
        .nth(1)
        .ok_or("missing README task groups")?
        .split("\n## ")
        .next()
        .ok_or("missing README task groups end")?;
    for line in groups.lines().filter(|line| line.starts_with("- [")) {
        let link = line
            .split("/blob/main/docs/guide/")
            .nth(1)
            .ok_or("missing task guide link")?;
        let page = link.split(')').next().ok_or("missing guide link end")?;
        assert!(
            root.join("docs/guide").join(page).is_file(),
            "missing {page}"
        );
        assert!(index.contains(&format!("]({page})")), "index omits {page}");
    }
    assert!(index.contains("## Which function do I need?"));
    Ok(())
}

fn documentation_pages() -> Result<Vec<std::path::PathBuf>, std::io::Error> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    pages.push(root.join("docs/pages/examples.md"));
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    Ok(pages)
}

// Given documented Rust blocks, when tested, then each complete body matches a named test.
#[test]
fn guide_blocks_match_runnable_tests() -> Result<(), Box<dyn core::error::Error>> {
    let source = include_str!("doc_examples.rs");
    for path in documentation_pages()? {
        let page = std::fs::read_to_string(&path)?;
        let prefix = path
            .file_stem()
            .and_then(std::ffi::OsStr::to_str)
            .ok_or("missing page name")?
            .to_lowercase()
            .replace('-', "_");
        for (index, section) in page.split("```rust\n").skip(1).enumerate() {
            let block = section.split("```").next().ok_or("missing Rust block")?;
            let name = format!("fn {prefix}_block_{}_", index + 1);
            let body = source.split(&name).nth(1).ok_or("missing example test")?;
            let body = body.split("#[test]").next().ok_or("missing test body")?;
            let block = block.split_whitespace().collect::<Vec<_>>().join(" ");
            let body = body.split_whitespace().collect::<Vec<_>>().join(" ");
            assert!(
                body.contains(&block),
                "{name}: copy the complete Rust block"
            );
        }
    }
    Ok(())
}

fn heading_anchor(heading: &str) -> String {
    heading
        .trim()
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            '-' | '_' => Some(c),
            c if c.is_alphanumeric() => Some(c),
            _ => None,
        })
        .collect()
}

fn check_document_link(
    page: &std::path::Path,
    root: &std::path::Path,
    link: &str,
) -> Result<(), Box<dyn core::error::Error>> {
    let (file, anchor) = link
        .split_once('#')
        .map_or((link, None), |(f, a)| (f, Some(a)));
    let target = if file.is_empty() {
        page.to_path_buf()
    } else {
        page.parent().ok_or("missing parent")?.join(file)
    };
    let target = target.canonicalize()?;
    assert!(
        target.starts_with(root),
        "{link}: target outside repository"
    );
    assert!(target.is_file(), "{link}: target must be a file");
    if let Some(anchor) = anchor {
        let content = std::fs::read_to_string(target)?;
        let found = content.lines().any(|line| {
            line.starts_with('#') && heading_anchor(line.trim_start_matches('#')) == anchor
        }) || content.contains(&format!("id=\"{anchor}\""));
        assert!(found, "{}: missing anchor {link}", page.display());
    }
    Ok(())
}

// Given README and guide links, when resolved, then files and fragments exist inside the repo.
#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    for path in documentation_pages()? {
        let page = std::fs::read_to_string(&path)?;
        for section in page.split("](").skip(1) {
            let link = section.split(')').next().ok_or("missing link end")?;
            if link.starts_with("https://") {
                continue;
            }
            check_document_link(&path, &root, link)?;
        }
    }
    Ok(())
}

// Given the README uncertainty section, when its example runs, then its output equals the README.
#[test]
fn readme_block_25_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::circular::circular_uniform_u;
    use ricemath_plates_shells::uncertain::Measured;
    use ricemath_plates_shells::{Edge, Plate, circular_uniform};

    fn main() -> Result<(), Box<dyn core::error::Error>> {
        let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
        let plain = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.25)?;
        let mplate = Plate::new_u(
            Measured::exact(210e9_f64),
            Measured::exact(0.01),
            Measured::exact(0.3),
        )?;
        let q = Measured::new(1e4, 500.0)?;
        let r = circular_uniform_u(
            &mplate,
            Edge::Clamped,
            Measured::exact(0.5),
            q,
            Measured::exact(0.25),
        )?;
        let w = r.w.map_err(|e| e.to_string())?;
        println!(
            "plain {:.6e}, uncertain {:.6e} +/- {:.6e}",
            plain[0], w.value, w.std_dev
        );
        Ok(())
    }
    main()?;
    assert_eq!(
        printed().trim_end(),
        readme_output(25)?.trim_end(),
        "block 25"
    );
    Ok(())
}

fn worked_example_output(n: usize) -> Result<String, Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("docs/pages/examples.md"))?;
    let section = page
        .split("```rust\n")
        .nth(n)
        .ok_or("missing worked example Rust block")?;
    let (_, after) = section
        .split_once("```text\n")
        .ok_or("missing worked example result")?;
    Ok(after
        .split("```")
        .next()
        .ok_or("missing worked example result end")?
        .to_string())
}

fn worked_example_python(n: usize) -> Result<String, Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("docs/pages/examples.md"))?;
    let section = page
        .split("```python\n")
        .nth(n)
        .ok_or("missing worked example Python block")?;
    Ok(section
        .split("```")
        .next()
        .ok_or("missing worked example Python block end")?
        .to_string())
}

// Given a worked plate example, when its Rust program runs, then printed result matches page.
#[test]
fn examples_block_1_plate_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, circular_uniform};

    fn main() -> Result<(), Box<dyn core::error::Error>> {
        let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
        let [w, _, _, _, _] = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.0)?;
        println!("deflection {w:.6e} m");
        Ok(())
    }
    main()?;
    assert_eq!(printed().trim_end(), worked_example_output(1)?.trim_end());
    let python = worked_example_python(1)?;
    assert!(python.contains("plates.circular_uniform(plate, plates.Edge.Clamped, 0.5, 1e4, 0.0)[0]"));
    assert!(python.contains("print(f\"deflection {w:.6e} m\")"));
    Ok(())
}

// Given a worked sphere example, when its Rust program runs, then printed result matches page.
#[test]
fn examples_block_2_sphere_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::sphere_pressure;

    fn main() -> Result<(), Box<dyn core::error::Error>> {
        let [meridian, hoop] = sphere_pressure(1e6_f64, 0.5)?;
        println!("meridian {meridian:.6e} N/m, hoop {hoop:.6e} N/m");
        Ok(())
    }
    main()?;
    assert_eq!(printed().trim_end(), worked_example_output(2)?.trim_end());
    let python = worked_example_python(2)?;
    assert!(python.contains("plates.sphere_pressure(1e6, 0.5)"));
    assert!(python.contains("print(f\"meridian {meridian:.6e} N/m, hoop {hoop:.6e} N/m\")"));
    Ok(())
}

// Given a worked roof example, when its Rust program runs, then printed result matches page.
#[test]
fn examples_block_3_roof_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::conical_roof_weight;

    fn main() -> Result<(), Box<dyn core::error::Error>> {
        let [meridian, hoop] = conical_roof_weight(2e3_f64, core::f64::consts::FRAC_PI_4, 5.0)?;
        println!("meridian {meridian:.6e} N/m, hoop {hoop:.6e} N/m");
        Ok(())
    }
    main()?;
    assert_eq!(printed().trim_end(), worked_example_output(3)?.trim_end());
    let python = worked_example_python(3)?;
    assert!(python.contains("plates.conical_roof_weight(2e3, math.pi / 4, 5.0)"));
    assert!(python.contains("print(f\"meridian {meridian:.6e} N/m, hoop {hoop:.6e} N/m\")"));
    Ok(())
}

// The printed result that the uncertainty guide shows after its n-th Rust block (n counts from 1).
fn uncertainty_guide(n: usize) -> Result<String, Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("docs/guide/numbers-with-an-uncertainty.md"))?;
    let section = page
        .split("```rust\n")
        .nth(n)
        .ok_or("missing guide Rust block")?;
    let (_, after) = section
        .split_once("```text\n")
        .ok_or("missing printed result")?;
    let text = after.split("```").next().ok_or("missing result end")?;
    Ok(text.to_string())
}

// Given the plain example of the uncertainty guide, when it runs, then its output equals the page.
#[test]
fn numbers_with_an_uncertainty_block_1_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::{Edge, Plate, circular_uniform};

    fn main() -> Result<(), Box<dyn core::error::Error>> {
        let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
        let [w, _slope, _mr, _mt, _qr] = circular_uniform(&plate, Edge::Clamped, 0.5, 1e4, 0.25)?;
        println!("deflection {w:.6e}");
        Ok(())
    }
    main()?;
    assert_eq!(printed().trim_end(), uncertainty_guide(1)?.trim_end());
    Ok(())
}

// Given the uncertain example of the guide, when it runs, then its output equals the page.
#[test]
fn numbers_with_an_uncertainty_block_2_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::circular::circular_uniform_u;
    use ricemath_plates_shells::uncertain::Measured;
    use ricemath_plates_shells::{Edge, Plate};

    fn main() -> Result<(), Box<dyn core::error::Error>> {
        let plate = Plate::new_u(
            Measured::exact(210e9_f64),
            Measured::exact(0.01),
            Measured::exact(0.3),
        )?;
        let q = Measured::new(1e4, 500.0)?;
        let result = circular_uniform_u(
            &plate,
            Edge::Clamped,
            Measured::exact(0.5),
            q,
            Measured::exact(0.25),
        )?;
        let w = result.w.map_err(|e| e.to_string())?;
        println!("deflection {:.6e} +/- {:.6e}", w.value, w.std_dev);
        Ok(())
    }
    main()?;
    assert_eq!(printed().trim_end(), uncertainty_guide(2)?.trim_end());
    Ok(())
}

// Given the warning example of the guide, when it runs, then the warning names the input r.
#[test]
fn numbers_with_an_uncertainty_block_3_example() -> Result<(), Box<dyn core::error::Error>> {
    use ricemath_plates_shells::circular::circular_uniform_u;
    use ricemath_plates_shells::uncertain::Measured;
    use ricemath_plates_shells::{Edge, Plate};

    fn main() -> Result<(), Box<dyn core::error::Error>> {
        let plate = Plate::new_u(
            Measured::exact(210e9_f64),
            Measured::exact(0.01),
            Measured::exact(0.3),
        )?;
        let result = circular_uniform_u(
            &plate,
            Edge::Clamped,
            Measured::exact(0.5),
            Measured::exact(1e4),
            Measured::new(0.0, 0.01)?,
        )?;
        let w = result.w.map_err(|e| e.to_string())?;
        println!("{}", w.warning.map_or(String::new(), |x| x.to_string()));
        Ok(())
    }
    main()?;
    assert_eq!(printed().trim_end(), uncertainty_guide(3)?.trim_end());
    Ok(())
}

// Given the guide, when its headings are read, then the second section is the no-change section.
#[test]
fn uncertainty_guide_second_section_says_nothing_changes() -> Result<(), Box<dyn core::error::Error>>
{
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let page = std::fs::read_to_string(root.join("docs/guide/numbers-with-an-uncertainty.md"))?;
    let second = page.lines().filter(|l| l.starts_with("## ")).nth(1);
    assert_eq!(second, Some("## Without uncertainty nothing changes"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    assert!(index.contains("](numbers-with-an-uncertainty.md)"));
    Ok(())
}
