//! Read-only plain API pins. Regenerate: `python3 tools/oracle/gen_plain_api.py`
//! The generator invokes the ignored dump test; no test writes any file.

mod common;
mod plain_support;

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::Path;

fn pinned() -> Result<BTreeMap<String, String>, Box<dyn core::error::Error>> {
    let text = std::fs::read_to_string("tests/data/plain_api.txt")?;
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let (key, value) = line.split_once('\t').ok_or("pin columns")?;
            Ok((key.to_owned(), value.to_owned()))
        })
        .collect()
}

fn differences(pins: &BTreeMap<String, String>, actual: &BTreeMap<String, String>) -> Vec<String> {
    pins.iter()
        .filter(|(key, value)| actual.get(*key) != Some(*value))
        .map(|(key, _)| key.clone())
        .collect()
}

#[test]
fn given_plain_api_when_checked_then_signatures_and_bits_stay_pinned()
-> Result<(), Box<dyn core::error::Error>> {
    let pins = pinned()?;
    assert!(!pins.is_empty(), "missing plain API pins");
    let actual = plain_support::snapshot()?;
    let changed = differences(&pins, &actual);
    assert!(
        changed.is_empty(),
        "changed or missing plain function: {changed:?}"
    );
    for name in plain_support::SCALARS {
        assert!(
            pins.contains_key(&format!("rust:{name}")),
            "missing signature pin for {name}"
        );
        for kind in ["f32", "f64"] {
            for point in 0..3 {
                assert!(
                    pins.contains_key(&format!("bits:{kind}:{name}:{point}")),
                    "missing result pins for {name}"
                );
            }
        }
    }
    assert!(
        pins.keys().any(|k| k.starts_with("c:")),
        "missing C signatures"
    );
    Ok(())
}

#[test]
fn given_changed_or_missing_pin_when_compared_then_function_is_named() {
    let pins = BTreeMap::from([
        (
            "rust:membrane::sphere_pressure".to_owned(),
            "old".to_owned(),
        ),
        (
            "bits:f64:membrane::sphere_pressure:0".to_owned(),
            "old bits".to_owned(),
        ),
    ]);
    for key in pins.keys() {
        let mut actual = pins.clone();
        actual.insert(key.clone(), "changed".to_owned());
        assert_eq!(differences(&pins, &actual), vec![key.clone()]);
        actual.remove(key);
        assert_eq!(differences(&pins, &actual), vec![key.clone()]);
    }
    let mut additions = pins.clone();
    additions.insert("rust:new_function".to_owned(), "new".to_owned());
    assert_eq!(differences(&pins, &additions), Vec::<String>::new());
}

#[test]
fn given_scope_table_when_inventory_checked_then_every_function_is_classified()
-> Result<(), Box<dyn core::error::Error>> {
    let doc = std::fs::read_to_string("docs/uncertainty-scope.md")?;
    let inventory = plain_support::signatures(Path::new(env!("CARGO_MANIFEST_DIR")))?;
    for key in inventory.keys().filter(|k| k.starts_with("rust:")) {
        let name = key.strip_prefix("rust:").ok_or("Rust key")?;
        let prefix = format!("| `{name}` |");
        let rows: Vec<_> = doc
            .lines()
            .filter(|line| line.starts_with(&prefix))
            .collect();
        assert_eq!(rows.len(), 1, "scope row missing or repeated: {name}");
        for row in rows {
            let cells: Vec<_> = row.split('|').map(str::trim).collect();
            let decision = cells.get(2).ok_or("scope decision")?;
            assert!(
                *decision == "In scope"
                    || decision
                        .strip_prefix("Out:")
                        .is_some_and(|reason| !reason.trim().is_empty()),
                "classification or reason missing: {name}"
            );
            assert!(
                cells.get(3).is_some_and(|cell| !cell.is_empty()),
                "input limits missing: {name}"
            );
            assert!(
                cells.get(4).is_some_and(|cell| !cell.is_empty()),
                "seam decision missing: {name}"
            );
        }
    }
    Ok(())
}

#[test]
fn ordinary_reference_route_remains_independent() {
    common::replay::<f64, _>("sphere_pressure", "-", |c| {
        Ok(ricemath_plates_shells::sphere_pressure(c.arg(0), c.arg(1))?.to_vec())
    });
}

#[test]
#[ignore = "output consumed only by tools/oracle/gen_plain_api.py"]
fn dump_plain_api() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = io::stdout().lock();
    for (key, value) in plain_support::snapshot()? {
        writeln!(out, "PIN\t{key}\t{value}")?;
    }
    Ok(())
}

#[test]
fn given_cargo_toml_when_read_then_libm_is_exact() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml"))
        .unwrap_or_default();
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("libm"))
        .unwrap_or_default();
    assert!(
        line.contains("\"=0.2.16\""),
        "libm must be \"=0.2.16\": {line}"
    );
    assert!(
        !line.contains("force-soft-floats"),
        "no force-soft-floats: {line}"
    );
}
