//! Source inventory and ordinary scalar calls shared by the read-only pin tests.

use ricemath_plates_shells::annular_edges::{AnnularEdge, annular_ring, annular_uniform_edges};
use ricemath_plates_shells::circular_offcentre::circular_offcentre;
use ricemath_plates_shells::levy_edges::{
    LevyEdge, levy_edges_hydrostatic, levy_edges_point, levy_edges_uniform,
};
use ricemath_plates_shells::{
    Edge, Error, Float, Plate, annular_inner_load, annular_uniform, circular_patch, circular_point,
    circular_uniform, cone_pressure, conical_roof_weight, cylinder_edge, cylinder_pressure,
    ellipsoid_pressure, levy_clamped, levy_simply_supported, navier_patch, navier_point,
    navier_uniform, sphere_pressure, spherical_dome_snow, spherical_dome_weight, torus_pressure,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub(crate) const SCALARS: &[&str] = &[
    "plate::new",
    "circular::circular_uniform",
    "circular_load::circular_point",
    "circular_load::circular_patch",
    "annular::annular_uniform",
    "annular::annular_inner_load",
    "annular_edges::annular_uniform_edges",
    "annular_edges::annular_ring",
    "circular_offcentre::circular_offcentre",
    "navier::navier_uniform",
    "navier::navier_patch",
    "navier::navier_point",
    "levy::levy_simply_supported",
    "levy::levy_clamped",
    "levy_edges::levy_edges_uniform",
    "levy_edges::levy_edges_hydrostatic",
    "levy_edges::levy_edges_point",
    "membrane::sphere_pressure",
    "membrane::cylinder_pressure",
    "membrane::cone_pressure",
    "membrane::ellipsoid_pressure",
    "membrane::torus_pressure",
    "dome::spherical_dome_weight",
    "dome::spherical_dome_snow",
    "dome::conical_roof_weight",
    "cylinder_edge::cylinder_edge",
];

pub(crate) fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

// These declarations have no braces in their types. Strip comments before scanning,
// so signatures quoted in rustdoc and C examples cannot enter the inventory.
fn uncomment(text: &str) -> String {
    let mut out = String::new();
    let mut block = false;
    for line in text.lines() {
        let mut rest = line;
        while !rest.is_empty() {
            if block {
                if let Some((_, tail)) = rest.split_once("*/") {
                    block = false;
                    rest = tail;
                } else {
                    break;
                }
            } else if let Some((head, tail)) = rest.split_once("/*") {
                if let Some((head, _)) = head.split_once("//") {
                    out.push_str(head);
                    break;
                }
                out.push_str(head);
                block = true;
                rest = tail;
            } else {
                out.push_str(rest.split_once("//").map_or(rest, |(head, _)| head));
                break;
            }
        }
        out.push('\n');
    }
    out
}

pub(crate) fn signatures(
    root: &Path,
) -> Result<BTreeMap<String, String>, Box<dyn core::error::Error>> {
    let mut result = BTreeMap::new();
    for entry in fs::read_dir(root.join("src"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let module = path.file_stem().ok_or("module name")?.to_string_lossy();
        let source = uncomment(&fs::read_to_string(&path)?);
        let text = if module == "float" {
            source
                .split_once("pub trait Float:")
                .ok_or("Float trait")?
                .1
                .split_once("\n}\n")
                .ok_or("Float end")?
                .0
        } else {
            &source
        };
        let marker = if module == "float" {
            "fn "
        } else {
            "pub(crate) fn "
        };
        for tail in text.split(marker).skip(1) {
            let end = if module == "float" {
                tail.find(['{', ';'])
            } else {
                tail.find('{')
            }
            .ok_or("signature end")?;
            let declaration = tail.get(..end).ok_or("signature range")?;
            let name = declaration
                .split(['<', '('])
                .next()
                .ok_or("function name")?;
            result.insert(
                format!("rust:{module}::{name}"),
                compact(&format!("{marker}{declaration}")),
            );
        }
    }
    let header = uncomment(&fs::read_to_string(
        root.join("capi/include/ricemath_platesshells.h"),
    )?);
    for declaration in header.lines().map(str::trim) {
        if let Some((before, _)) = declaration.split_once('(') {
            let name = before
                .split_whitespace()
                .last()
                .ok_or("C name")?
                .trim_start_matches('*');
            if name.starts_with("rm_platesshells_") {
                result.insert(
                    format!("c:{name}"),
                    compact(declaration.trim_end_matches(';')),
                );
            }
        }
    }
    Ok(result)
}

pub(crate) fn call<T: Float>(name: &str, point: u32) -> Result<Vec<T>, Error> {
    let t = T::from_f64;
    let k = f64::from(point);
    let plate = Plate::new(t(210e9 + k * 1e9), t(0.01 + k * 0.001), t(0.3))?;
    let edge = if point == 1 {
        Edge::SimplySupported
    } else {
        Edge::Clamped
    };
    let ae = if point == 1 {
        AnnularEdge::SimplySupported
    } else {
        AnnularEdge::Clamped
    };
    let le = if point == 1 {
        LevyEdge::SimplySupported
    } else {
        LevyEdge::Clamped
    };
    let load = t(1000.0 + 100.0 * k);
    let r = t(0.2 + 0.2 * k);
    let size = [t(2.0), t(3.0)];
    let at = [r, t(0.15 + 0.1 * k)];
    let value = match name {
        "plate::new" => vec![plate.e, plate.h, plate.nu, plate.d],
        "circular::circular_uniform" => circular_uniform(&plate, edge, t(1.0), load, r)?.to_vec(),
        "circular_load::circular_point" => circular_point(&plate, edge, t(1.0), load, r)?.to_vec(),
        "circular_load::circular_patch" => {
            circular_patch(&plate, edge, t(1.0), load, t(0.5), r)?.to_vec()
        }
        "annular::annular_uniform" => {
            annular_uniform(&plate, edge, t(1.0), t(0.1), load, r)?.to_vec()
        }
        "annular::annular_inner_load" => {
            annular_inner_load(&plate, edge, t(1.0), t(0.1), load, r)?.to_vec()
        }
        "annular_edges::annular_uniform_edges" => {
            annular_uniform_edges(&plate, [AnnularEdge::Free, ae], t(1.0), t(0.1), load, r)?
                .to_vec()
        }
        "annular_edges::annular_ring" => annular_ring(
            &plate,
            [ae, AnnularEdge::Free],
            t(1.0),
            t(0.1),
            load,
            t(0.5),
            r,
        )?
        .to_vec(),
        "circular_offcentre::circular_offcentre" => {
            circular_offcentre(&plate, edge, t(1.0), load, t(0.3), at, 12)?.to_vec()
        }
        "navier::navier_uniform" => navier_uniform(&plate, size, load, at, 5)?.to_vec(),
        "navier::navier_patch" => {
            navier_patch(&plate, size, load, [t(0.8), t(1.0), t(0.4), t(0.5)], at, 5)?.to_vec()
        }
        "navier::navier_point" => {
            navier_point(&plate, size, load, [t(0.8), t(1.0)], at, 5)?.to_vec()
        }
        "levy::levy_simply_supported" => levy_simply_supported(&plate, size, load, at, 5)?.to_vec(),
        "levy::levy_clamped" => levy_clamped(&plate, size, load, at, 5)?.to_vec(),
        "levy_edges::levy_edges_uniform" => {
            levy_edges_uniform(&plate, [le; 2], size, load, at, 5)?.to_vec()
        }
        "levy_edges::levy_edges_hydrostatic" => {
            levy_edges_hydrostatic(&plate, [le; 2], size, [load, t(500.0)], at, 5)?.to_vec()
        }
        "levy_edges::levy_edges_point" => {
            levy_edges_point(&plate, [le; 2], size, load, [t(0.8), t(0.5)], at, 5)?.to_vec()
        }
        _ => return shell_call(name, load, r, &plate),
    };
    Ok(value)
}

fn shell_call<T: Float>(name: &str, load: T, r: T, plate: &Plate<T>) -> Result<Vec<T>, Error> {
    let t = T::from_f64;
    let value = match name {
        "membrane::sphere_pressure" => sphere_pressure(load, r)?.to_vec(),
        "membrane::cylinder_pressure" => cylinder_pressure(load, r)?.to_vec(),
        "membrane::cone_pressure" => cone_pressure(load, r, t(1.0))?.to_vec(),
        "membrane::ellipsoid_pressure" => ellipsoid_pressure(load, t(1.0), t(2.0), r)?.to_vec(),
        "membrane::torus_pressure" => torus_pressure(load, t(1.0), t(3.0), r)?.to_vec(),
        "dome::spherical_dome_weight" => spherical_dome_weight(load, t(1.0), r)?.to_vec(),
        "dome::spherical_dome_snow" => spherical_dome_snow(load, t(1.0), r)?.to_vec(),
        "dome::conical_roof_weight" => conical_roof_weight(load, r, t(1.0))?.to_vec(),
        "cylinder_edge::cylinder_edge" => {
            cylinder_edge(plate, t(1.0), [load, t(500.0)], r)?.to_vec()
        }
        _ => {
            return Err(Error::InvalidInput {
                name: "pin",
                reason: "unknown scalar",
            });
        }
    };
    Ok(value)
}

pub(crate) fn snapshot() -> Result<BTreeMap<String, String>, Box<dyn core::error::Error>> {
    let mut rows = signatures(Path::new(env!("CARGO_MANIFEST_DIR")))?;
    for name in SCALARS {
        for point in 0..3 {
            let a = call::<f64>(name, point)?
                .into_iter()
                .map(|v| format!("{:016x}", v.to_bits()))
                .collect::<Vec<_>>()
                .join(",");
            let b = call::<f32>(name, point)?
                .into_iter()
                .map(|v| format!("{:08x}", v.to_bits()))
                .collect::<Vec<_>>()
                .join(",");
            rows.insert(format!("bits:f64:{name}:{point}"), a);
            rows.insert(format!("bits:f32:{name}:{point}"), b);
        }
    }
    Ok(rows)
}
