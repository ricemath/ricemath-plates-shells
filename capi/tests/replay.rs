//! Replay fixture rows through the C boundary and compare concurrent calls with serial calls.
#![cfg(test)]

use core::ffi::c_char;
use ricemath_plates_shells::{self as core_api, Edge, Error, Float, Plate};
use ricemath_plates_shells_capi::{self as capi, RmPlatesshellsErrorDetail};

#[derive(Debug)]
struct Row<'a> {
    function: &'a str,
    method: &'a str,
    label: &'a str,
    args: Vec<&'a str>,
    index: &'a str,
}

impl Row<'_> {
    fn arg<T: Float>(&self, i: usize) -> T {
        T::from_f64(self.args[i].parse().unwrap())
    }

    fn count(&self, i: usize) -> u32 {
        self.args[i].parse().unwrap_or(0)
    }
}

fn rows(text: &str) -> Vec<Row<'_>> {
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("function\t"))
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 10, "bad fixture row: {line}");
            Row {
                function: fields[0],
                method: fields[1],
                label: fields[2],
                args: fields[3].split(',').collect(),
                index: fields[4],
            }
        })
        .collect()
}

fn text(chars: &[c_char]) -> String {
    chars
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| char::from(c.to_ne_bytes()[0]))
        .collect()
}

fn detail() -> RmPlatesshellsErrorDetail {
    RmPlatesshellsErrorDetail {
        code: -1,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Snapshot {
    code: i32,
    bits: Vec<u64>,
    detail_code: i32,
    field: String,
}

type Positions = &'static [(&'static str, i32)];

// This table is independent of the C library's error_code implementation.
fn expected(error: &Error, positions: Positions) -> Result<(i32, &'static str), String> {
    match error {
        Error::InvalidInput { name, .. } => positions
            .iter()
            .find(|(field, _)| field == name)
            .map(|(_, position)| (1 + 256 * (position + 1), *name))
            .ok_or_else(|| format!("missing error position: {name}")),
        other => Err(format!("unmapped core error: {other:?}")),
    }
}

macro_rules! arg {
    ($r:ident, $t:ty, scalar($i:literal)) => { $r.arg::<$t>($i) };
    ($r:ident, $t:ty, count($i:literal)) => { $r.count($i) };
    ($r:ident, $t:ty, pair($($i:literal),+)) => { [$($r.arg::<$t>($i)),+] };
}
macro_rules! core_arg {
    ($r:ident, $t:ty, plate()) => { &Plate::new($r.arg::<$t>(0), $r.arg::<$t>(1), $r.arg::<$t>(2))? };
    ($r:ident, $t:ty, edge()) => { if $r.method == "clamped" { Edge::Clamped } else { Edge::SimplySupported } };
    ($r:ident, $t:ty, $k:ident($($i:literal),*)) => { arg!($r, $t, $k($($i),*)) };
}
macro_rules! c_arg {
    ($r:ident, $t:ty, plate()) => { &capi::RmPlatesshellsPlate { e: $r.arg::<$t>(0), h: $r.arg::<$t>(1), nu: $r.arg::<$t>(2) } };
    ($r:ident, $t:ty, edge()) => { i32::from($r.method == "clamped") };
    ($r:ident, $t:ty, pair($($i:literal),+)) => { &arg!($r, $t, pair($($i),+)) };
    ($r:ident, $t:ty, $k:ident($i:literal)) => { arg!($r, $t, $k($i)) };
}
macro_rules! pick {
    (double, $a:ident, $b:ident) => {
        capi::$a
    };
    (single, $a:ident, $b:ident) => {
        capi::$b
    };
}

// Each row names the core path, both C names, output fields, argument layout and error positions once.
#[rustfmt::skip]
macro_rules! functions {
    ($m:ident, $($context:tt)*) => { $m! { ($($context)*)
        circular_uniform, rm_platesshells_circular_uniform, rm_platesshells_circular_uniform_f32, RmPlatesshellsResult5[w,slope,mr,mt,shear], (plate(),edge(),scalar(3),scalar(4),scalar(5)), [("e",0),("h",0),("nu",0),("a",2),("q",3),("r",4)];
        circular_point, rm_platesshells_circular_point, rm_platesshells_circular_point_f32, RmPlatesshellsResult5[w,slope,mr,mt,shear], (plate(),edge(),scalar(3),scalar(4),scalar(5)), [("e",0),("h",0),("nu",0),("a",2),("p",3),("r",4)];
        circular_patch, rm_platesshells_circular_patch, rm_platesshells_circular_patch_f32, RmPlatesshellsResult5[w,slope,mr,mt,shear], (plate(),edge(),scalar(3),scalar(4),scalar(5),scalar(6)), [("e",0),("h",0),("nu",0),("a",2),("q",3),("c",4),("r",5)];
        annular_uniform, rm_platesshells_annular_uniform, rm_platesshells_annular_uniform_f32, RmPlatesshellsResult5[w,slope,mr,mt,shear], (plate(),edge(),scalar(3),scalar(4),scalar(5),scalar(6)), [("e",0),("h",0),("nu",0),("a",2),("b",3),("q",4),("r",5)];
        annular_inner_load, rm_platesshells_annular_inner_load, rm_platesshells_annular_inner_load_f32, RmPlatesshellsResult5[w,slope,mr,mt,shear], (plate(),edge(),scalar(3),scalar(4),scalar(5),scalar(6)), [("e",0),("h",0),("nu",0),("a",2),("b",3),("p",4),("r",5)];
        cylinder_edge, rm_platesshells_cylinder_edge, rm_platesshells_cylinder_edge_f32, RmPlatesshellsResult4[w,slope,mx,qx], (plate(),scalar(3),pair(4,5),scalar(6)), [("e",0),("h",0),("nu",0),("radius",1),("m0",2),("q0",2),("x",3)];
        sphere_pressure, rm_platesshells_sphere_pressure, rm_platesshells_sphere_pressure_f32, RmPlatesshellsResult2[n_meridian,n_hoop], (scalar(0),scalar(1)), [("p",0),("radius",1)];
        cylinder_pressure, rm_platesshells_cylinder_pressure, rm_platesshells_cylinder_pressure_f32, RmPlatesshellsResult2[n_meridian,n_hoop], (scalar(0),scalar(1)), [("p",0),("radius",1)];
        cone_pressure, rm_platesshells_cone_pressure, rm_platesshells_cone_pressure_f32, RmPlatesshellsResult2[n_meridian,n_hoop], (scalar(0),scalar(1),scalar(2)), [("p",0),("alpha",1),("r0",2)];
        ellipsoid_pressure, rm_platesshells_ellipsoid_pressure, rm_platesshells_ellipsoid_pressure_f32, RmPlatesshellsResult2[n_meridian,n_hoop], (scalar(0),scalar(1),scalar(2),scalar(3)), [("p",0),("a",1),("b",2),("phi",3)];
        torus_pressure, rm_platesshells_torus_pressure, rm_platesshells_torus_pressure_f32, RmPlatesshellsResult2[n_meridian,n_hoop], (scalar(0),scalar(1),scalar(2),scalar(3)), [("p",0),("a",1),("r0",2),("phi",3)];
        spherical_dome_weight, rm_platesshells_spherical_dome_weight, rm_platesshells_spherical_dome_weight_f32, RmPlatesshellsResult2[n_meridian,n_hoop], (scalar(0),scalar(1),scalar(2)), [("g",0),("radius",1),("phi",2)];
        spherical_dome_snow, rm_platesshells_spherical_dome_snow, rm_platesshells_spherical_dome_snow_f32, RmPlatesshellsResult2[n_meridian,n_hoop], (scalar(0),scalar(1),scalar(2)), [("s",0),("radius",1),("phi",2)];
        conical_roof_weight, rm_platesshells_conical_roof_weight, rm_platesshells_conical_roof_weight_f32, RmPlatesshellsResult2[n_meridian,n_hoop], (scalar(0),scalar(1),scalar(2)), [("g",0),("alpha",1),("s",2)];
        navier_uniform, rm_platesshells_navier_uniform, rm_platesshells_navier_uniform_f32, RmPlatesshellsResultMoments[w,mx,my,mxy], (plate(),pair(3,4),scalar(5),pair(6,7),count(8)), [("e",0),("h",0),("nu",0),("size",1),("q",2),("at",3),("terms",4)];
        navier_patch, rm_platesshells_navier_patch, rm_platesshells_navier_patch_f32, RmPlatesshellsResultMoments[w,mx,my,mxy], (plate(),pair(3,4),scalar(5),pair(6,7,8,9),pair(10,11),count(12)), [("e",0),("h",0),("nu",0),("size",1),("q",2),("patch",3),("at",4),("terms",5)];
        navier_point, rm_platesshells_navier_point, rm_platesshells_navier_point_f32, RmPlatesshellsResultMoments[w,mx,my,mxy], (plate(),pair(3,4),scalar(5),pair(6,7),pair(8,9),count(10)), [("e",0),("h",0),("nu",0),("size",1),("p",2),("load",3),("at",4),("terms",5)];
        levy_simply_supported, rm_platesshells_levy_simply_supported, rm_platesshells_levy_simply_supported_f32, RmPlatesshellsResultMoments[w,mx,my,mxy], (plate(),pair(3,4),scalar(5),pair(6,7),count(8)), [("e",0),("h",0),("nu",0),("size",1),("q",2),("at",3),("terms",4)];
        levy_clamped, rm_platesshells_levy_clamped, rm_platesshells_levy_clamped_f32, RmPlatesshellsResultMoments[w,mx,my,mxy], (plate(),pair(3,4),scalar(5),pair(6,7),count(8)), [("e",0),("h",0),("nu",0),("size",1),("q",2),("at",3),("terms",4)];
    } };
}

macro_rules! dispatch {
    (($r:ident, $t:ty, $precision:ident)
     $($core:ident, $c64:ident, $c32:ident, $out:ident[$($field:ident),+],
       ($($kind:ident($($i:literal),*)),*), $positions:expr;)+) => {
        match $r.function {
            $(stringify!($core) => {
                let core = (|| -> Result<Vec<$t>, Error> {
                    Ok(core_api::$core($(core_arg!($r, $t, $kind($($i),*))),*)?.to_vec())
                })();
                // The core and C calls construct independent plates, arrays and output buffers.
                let mut out = capi::$out { $($field: <$t>::NAN),+ };
                let mut detail = detail();
                // SAFETY: every input points to a live value for this call; outputs are exclusive locals.
                let code = unsafe { pick!($precision, $c64, $c32)(
                    $(c_arg!($r, $t, $kind($($i),*))),*, &mut out, &mut detail
                ) };
                let snapshot = Snapshot {
                    code, bits: vec![$(u64::from(out.$field.to_bits())),+],
                    detail_code: detail.code, field: text(&detail.field),
                };
                let positions: Positions = &$positions;
                Some((core, snapshot, positions))
            },)+
            _ => None,
        }
    };
}

#[derive(Default)]
struct Differences {
    count: usize,
    lines: Vec<String>,
}
impl Differences {
    fn check(&mut self, row: &Row<'_>, result: Result<(), String>) {
        if let Err(why) = result {
            self.count += 1;
            if self.lines.len() < 20 {
                self.lines.push(format!(
                    "{} {} {} [{}]: {why}",
                    row.function, row.method, row.label, row.index
                ));
            }
        }
    }
    fn finish(self) {
        assert_eq!(
            self.count,
            0,
            "{} differences (first 20):\n{}",
            self.count,
            self.lines.join("\n")
        );
    }
}

macro_rules! suite {
    ($module:ident, $t:ty, $precision:ident, $file:literal) => {
        mod $module {
            use super::*;
            const FIXTURES: &str = include_str!($file);
            fn call(row: &Row<'_>) -> Option<(Result<Vec<$t>, Error>, Snapshot, Positions)> {
                functions!(dispatch, row, $t, $precision)
            }
            fn compare(
                core: Result<Vec<$t>, Error>,
                got: &Snapshot,
                positions: Positions,
            ) -> Result<(), String> {
                let (code, field, bits) = match core {
                    Ok(values) => (
                        0,
                        "",
                        values.into_iter().map(|v| u64::from(v.to_bits())).collect(),
                    ),
                    Err(error) => {
                        let (code, field) = expected(&error, positions)?;
                        (
                            code,
                            field,
                            vec![u64::from(<$t>::NAN.to_bits()); got.bits.len()],
                        )
                    }
                };
                if (got.code, got.detail_code, got.field.as_str(), &got.bits)
                    == (code, code, field, &bits)
                {
                    Ok(())
                } else {
                    Err(format!(
                        "expected code={code} field={field:?} bits={bits:?}; got {got:?}"
                    ))
                }
            }
            #[test]
            fn fixture_replay() {
                let mut differences = Differences::default();
                let (mut used, mut skipped, mut errors) = (0, 0, 0);
                for row in rows(FIXTURES) {
                    if let Some((core, got, positions)) = call(&row) {
                        used += 1;
                        errors += usize::from(core.is_err());
                        differences.check(&row, compare(core, &got, positions));
                    } else {
                        skipped += 1;
                    }
                }
                println!(
                    "{}: total={} replayed={used} errors={errors} skipped={skipped}",
                    stringify!($t),
                    used + skipped
                );
                differences.finish();
            }
            #[test]
            fn threads_match_serial() {
                let rows: Vec<_> = rows(FIXTURES)
                    .into_iter()
                    .filter(|row| {
                        matches!(
                            row.function,
                            "circular_uniform"
                                | "sphere_pressure"
                                | "spherical_dome_weight"
                                | "cylinder_edge"
                        )
                    })
                    .collect();
                let serial: Vec<_> = rows.iter().map(|row| call(row).unwrap().1).collect();
                assert!(!serial.is_empty());
                std::thread::scope(|scope| {
                    for worker in 0..4 {
                        let rows = &rows;
                        let serial = &serial;
                        scope.spawn(move || {
                            let mut differences = Differences::default();
                            for repeat in 0..3 {
                                let start = worker * rows.len() / 4 + repeat;
                                for offset in 0..rows.len() {
                                    let index = (start + offset) % rows.len();
                                    let got = call(&rows[index]).unwrap().1;
                                    let result = if got == serial[index] {
                                        Ok(())
                                    } else {
                                        Err(format!(
                                            "thread {worker} repeat {repeat}: {got:?} != {:?}",
                                            serial[index]
                                        ))
                                    };
                                    differences.check(&rows[index], result);
                                }
                            }
                            differences.finish();
                        });
                    }
                });
                println!(
                    "{}: {} rows, 4 threads, 3 repetitions",
                    stringify!($t),
                    rows.len()
                );
            }
        }
    };
}
suite!(double, f64, double, "../../tests/fixtures/cases.tsv");
suite!(single, f32, single, "../../tests/fixtures/cases_f32.tsv");
