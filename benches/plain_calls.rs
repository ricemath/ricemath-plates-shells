//! Plain scalar timings without dependencies.
//! Run: `cargo bench --offline --locked -j 2 --bench plain_calls -- --test --ignored --nocapture`

#[cfg(test)]
mod tests {
    use core::hint::black_box;
    use core::time::Duration;
    use ricemath_plates_shells::{
        Edge, Error, Plate, circular_uniform, cylinder_pressure, sphere_pressure,
    };
    use std::io::{self, Write};
    use std::time::Instant;

    fn elapsed(run: &mut impl FnMut() -> Result<(), Error>, count: u32) -> Result<Duration, Error> {
        let start = Instant::now();
        for _ in 0..count {
            run()?;
        }
        Ok(start.elapsed())
    }

    fn measure(
        mut run: impl FnMut() -> Result<(), Error>,
    ) -> Result<f64, Box<dyn core::error::Error>> {
        let mut count = 1_u32;
        while elapsed(&mut run, count)? < Duration::from_millis(20) {
            count = count.checked_mul(2).ok_or("timer range")?;
        }
        let mut samples = [Duration::ZERO; 7];
        for sample in &mut samples {
            *sample = elapsed(&mut run, count)?;
        }
        samples.sort_unstable();
        let median = samples.into_iter().nth(3).ok_or("no median")?;
        Ok(median.as_secs_f64() * 1e9 / f64::from(count))
    }

    #[test]
    #[ignore = "manual timing run; no speed threshold"]
    fn measure_plain_calls() -> Result<(), Box<dyn core::error::Error>> {
        let plate = Plate::new(210e9_f64, 0.01, 0.3)?;
        for name in ["sphere_pressure", "cylinder_pressure", "circular_uniform"] {
            let ns = measure(|| {
                match name {
                    "sphere_pressure" => {
                        black_box(sphere_pressure(black_box(1000.0_f64), black_box(0.5))?);
                    }
                    "cylinder_pressure" => {
                        black_box(cylinder_pressure(black_box(1000.0_f64), black_box(0.5))?);
                    }
                    _ => {
                        black_box(circular_uniform(
                            black_box(&plate),
                            black_box(Edge::Clamped),
                            black_box(0.5),
                            black_box(1000.0),
                            black_box(0.2),
                        )?);
                    }
                }
                Ok(())
            })?;
            writeln!(io::stdout().lock(), "| {name} | f64 | {ns:.3} |")?;
        }
        Ok(())
    }

    #[test]
    fn plain_measurements_are_documented() -> Result<(), Box<dyn core::error::Error>> {
        let doc = std::fs::read_to_string("docs/benchmarks.md")?;
        for name in ["sphere_pressure", "cylinder_pressure", "circular_uniform"] {
            let prefix = format!("| {name} | f64 |");
            let rows: Vec<_> = doc
                .lines()
                .filter(|line| line.starts_with(&prefix))
                .collect();
            assert_eq!(rows.len(), 1, "{name}: missing timing");
            for row in rows {
                let ns: f64 = row
                    .trim_end_matches('|')
                    .split('|')
                    .next_back()
                    .ok_or("timing")?
                    .trim()
                    .parse()?;
                assert!(ns.is_finite() && ns > 0.0, "{name}: invalid timing");
            }
        }
        assert!(doc.contains("cargo bench --offline --locked -j 2 --bench plain_calls"));
        Ok(())
    }
}
