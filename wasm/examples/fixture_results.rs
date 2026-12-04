//! Native numbered-call results for fixture replays in other languages.
use core::error::Error;
use std::io::{self, Write};

use ricemath_plates_shells::Float;
use ricemath_plates_shells_wasm::{FUNCTION_NAMES, Fault, call};

fn hex(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".into();
    }
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn replay<T: Float>(
    text: &str,
    precision: &str,
    writer: &mut impl Write,
) -> Result<usize, Box<dyn Error>> {
    let mut count = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, method, label, arguments, index, error, ..] = fields.as_slice() else {
            return Err("bad fixture columns".into());
        };
        let mut args = arguments
            .split(',')
            .map(str::parse)
            .collect::<Result<Vec<f64>, _>>()?;
        // Plate has no standalone ABI entry: exercise its construction through a loaded plate.
        let function_name = if *name == "plate" {
            args.extend([0.0, 1.0, 1.0, 0.0]);
            "circular_uniform"
        } else {
            if *method != "-" {
                let edge = match *method {
                    "ss" => 0.0,
                    "clamped" => 1.0,
                    _ => return Err("unknown fixture edge".into()),
                };
                args.insert(3, edge);
            }
            name
        };
        let function = FUNCTION_NAMES
            .iter()
            .position(|n| n.to_bytes() == function_name.as_bytes())
            .ok_or("unknown fixture function")?;
        let mut out = Vec::new();
        let (status, field) = match call::<T>(u32::try_from(function)?, &args, &mut out) {
            Ok(()) if *error == "-" => (0, "-".to_owned()),
            Ok(()) => return Err(format!("{precision} {name} {label}: expected {error}").into()),
            Err(Fault::BadCall(reason)) => {
                return Err(format!("{name} {label}: BadCall: {reason}").into());
            }
            Err(Fault::Core(fault)) => {
                let detail = fault.detail();
                let bytes: Vec<_> = detail
                    .field
                    .iter()
                    .take_while(|b| **b != 0)
                    .flat_map(|b| b.to_ne_bytes())
                    .collect();
                let field = String::from_utf8(bytes)?;
                if *error != format!("InvalidInput:{field}") || detail.code & 255 != 1 {
                    return Err(format!(
                        "{precision} {name} {label}: expected {error}, got {fault:?}"
                    )
                    .into());
                }
                (detail.code, field)
            }
        };
        writeln!(
            writer,
            "R\t{precision}\t{function}\t{name}/{method}/{label}/{index}\t{}\t{}\t{status}\t{field}",
            hex(&args),
            hex(&out)
        )?;
        count += 1;
    }
    Ok(count)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut writer = io::BufWriter::new(io::stdout().lock());
    let count = replay::<f64>(
        include_str!("../../tests/fixtures/cases.tsv"),
        "f64",
        &mut writer,
    )? + replay::<f32>(
        include_str!("../../tests/fixtures/cases_f32.tsv"),
        "f32",
        &mut writer,
    )?;
    writeln!(writer, "END {count}")?;
    writer.flush()?;
    Ok(())
}
