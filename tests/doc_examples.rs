//! Runnable README and guide examples, task coverage and repository link checks.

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
        .split("Choose by task:")
        .nth(1)
        .ok_or("missing README task groups")?
        .split("\nAll items are at the crate root.")
        .next()
        .ok_or("missing README task groups end")?;
    for line in groups.lines().filter(|line| line.starts_with("- [")) {
        let link = line
            .split("](https://github.com/ricemath/ricemath-plates-shells/blob/main/docs/guide/")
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
        if path.file_name().is_some_and(|name| name == "README.md") {
            continue;
        }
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
    let link = if let Some(relative) =
        link.strip_prefix("https://github.com/ricemath/ricemath-plates-shells/blob/main/")
    {
        return check_document_link(&root.join("README.md"), root, relative);
    } else if link.starts_with("https://") {
        return Ok(());
    } else {
        link
    };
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
            check_document_link(&path, &root, link)?;
        }
    }
    Ok(())
}

fn readme_example_program() -> Result<(String, String), Box<dyn core::error::Error>> {
    use core::fmt::Write as _;

    let readme = include_str!("../README.md");
    let mut program = String::new();
    let mut expected = String::new();
    let mut calls = String::new();
    for (index, section) in readme.split("```rust\n").skip(1).enumerate() {
        let (code, after) = section.split_once("```").ok_or("unclosed Rust block")?;
        let after = after.trim_start();
        let output = after
            .strip_prefix("```output\n")
            .ok_or("missing example output")?
            .split_once("```")
            .ok_or("unclosed output block")?
            .0;
        expected.push_str(output);
        let body = if code.contains("fn main()") {
            code.replace("fn main()", "pub fn main()")
        } else {
            format!(
                "pub fn main() -> Result<(), Box<dyn core::error::Error>> {{\n{code}\nOk(())\n}}"
            )
        };
        writeln!(program, "mod example_{index} {{\n{body}\n}}")?;
        let propagate = if code.contains("fn main() {") {
            ""
        } else {
            "?"
        };
        writeln!(calls, "example_{index}::main(){propagate};")?;
    }
    writeln!(
        program,
        "fn main() -> Result<(), Box<dyn core::error::Error>> {{\n{calls}Ok(())\n}}"
    )?;
    Ok((program, expected))
}

// Given README examples, when their exact source runs, then stdout equals the following output block.
#[test]
fn readme_examples_print_documented_results() -> Result<(), Box<dyn core::error::Error>> {
    let (program, expected) = readme_example_program()?;
    let temporary = std::env::temp_dir().join(format!("plates-readme-{}", std::process::id()));
    std::fs::create_dir_all(&temporary)?;
    let source = temporary.join("examples.rs");
    let binary = temporary.join(format!("examples{}", std::env::consts::EXE_SUFFIX));
    std::fs::write(&source, program)?;
    compile_readme_examples(&source, &binary)?;
    let actual = std::process::Command::new(&binary).output()?;
    assert!(
        actual.status.success(),
        "{}",
        String::from_utf8_lossy(&actual.stderr)
    );
    assert_eq!(String::from_utf8(actual.stdout)?, expected);
    std::fs::remove_dir_all(temporary)?;
    Ok(())
}

fn compile_readme_examples(
    source: &std::path::Path,
    binary: &std::path::Path,
) -> Result<(), Box<dyn core::error::Error>> {
    let executable = std::env::current_exe()?;
    let profile = executable
        .ancestors()
        .find(|path| path.join("build").is_dir())
        .ok_or("missing build directory")?;
    let mut pending = vec![profile.join("deps"), profile.join("build")];
    let mut libraries = Vec::new();
    while let Some(directory) = pending.pop() {
        if !directory.is_dir() {
            continue;
        }
        for entry in std::fs::read_dir(directory)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else if path
                .extension()
                .is_some_and(|extension| extension == "rlib")
            {
                libraries.push(path);
            }
        }
    }
    let library = libraries
        .iter()
        .find(|path| {
            path.file_name()
                .and_then(std::ffi::OsStr::to_str)
                .is_some_and(|name| name.starts_with("libricemath_plates_shells-"))
        })
        .ok_or("missing compiled crate")?;
    let directories: std::collections::BTreeSet<_> =
        libraries.iter().filter_map(|path| path.parent()).collect();
    let mut compiler = std::process::Command::new("rustc");
    for directory in directories.iter().filter(|path| path.is_dir()) {
        compiler
            .arg("-L")
            .arg(format!("dependency={}", directory.display()));
    }
    let compilation = compiler
        .args(["--edition=2024", "--crate-name", "readme_examples"])
        .arg(source)
        .arg("-o")
        .arg(binary)
        .arg("--extern")
        .arg(format!("ricemath_plates_shells={}", library.display()))
        .output()?;
    assert!(
        compilation.status.success(),
        "{}",
        String::from_utf8_lossy(&compilation.stderr)
    );
    Ok(())
}
