//! Dependency-free timings and checks for the batch performance document.
//! Run with `cargo bench --bench batch -- --test --ignored --nocapture`.

#[cfg(test)]
mod tests {
    use core::hint::black_box;
    use core::time::Duration;
    use ricemath_plates_shells::{
        BatchError, Error, Float, batch_kernel, cylinder_pressure, cylinder_pressure_batch,
        sphere_pressure, sphere_pressure_batch,
    };
    use std::io::{self, Write};
    use std::time::Instant;

    type Scalar<T> = fn(T, T) -> Result<[T; 2], Error>;
    type Batch<T> = fn(&[T], &[T], &mut [Result<[T; 2], Error>]) -> Result<(), BatchError>;

    fn elapsed(
        run: &mut impl FnMut() -> Result<(), BatchError>,
        repeats: u32,
    ) -> Result<Duration, BatchError> {
        let start = Instant::now();
        for _ in 0..repeats {
            run()?;
        }
        Ok(start.elapsed())
    }

    fn measure(
        mut run: impl FnMut() -> Result<(), BatchError>,
        count: u32,
    ) -> Result<f64, Box<dyn core::error::Error>> {
        let mut repeats = 1;
        while elapsed(&mut run, repeats)? < Duration::from_millis(20) {
            repeats = repeats
                .checked_mul(2)
                .ok_or_else(|| io::Error::other("timer range"))?;
        }
        let mut samples = [Duration::ZERO; 7];
        for sample in &mut samples {
            *sample = elapsed(&mut run, repeats)?;
        }
        samples.sort_unstable();
        let median = samples
            .into_iter()
            .nth(3)
            .ok_or_else(|| io::Error::other("no sample"))?;
        Ok(median.as_secs_f64() * 1e9 / f64::from(repeats) / f64::from(count))
    }

    fn row<T: Float>(
        name: &str,
        kind: &str,
        count: u32,
        scalar: Scalar<T>,
        batch: Batch<T>,
    ) -> Result<(), Box<dyn core::error::Error>> {
        let p: Vec<_> = (0..count)
            .map(|i| T::from_f64(1000.0 + f64::from(i % 97)))
            .collect();
        let r: Vec<_> = (0..count)
            .map(|i| T::from_f64(0.25 + f64::from(i % 31) / 64.0))
            .collect();
        let mut out = vec![Ok([T::ZERO; 2]); p.len()];
        let scalar_ns = measure(
            || {
                for ((o, &x), &y) in out.iter_mut().zip(black_box(&p)).zip(black_box(&r)) {
                    *o = scalar(x, y);
                }
                black_box(&out);
                Ok(())
            },
            count,
        )?;
        let batch_ns = measure(
            || {
                batch(black_box(&p), black_box(&r), black_box(&mut out))?;
                black_box(&out);
                Ok(())
            },
            count,
        )?;
        writeln!(
            io::stdout().lock(),
            "| {name} | {kind} | {count} | {} | {scalar_ns:.3} | {batch_ns:.3} |",
            batch_kernel()
        )?;
        Ok(())
    }

    fn rows<T: Float>(kind: &str) -> Result<(), Box<dyn core::error::Error>> {
        for count in [64, 1000, 100_000] {
            row(
                "sphere_pressure_batch",
                kind,
                count,
                sphere_pressure::<T>,
                sphere_pressure_batch::<T>,
            )?;
            row(
                "cylinder_pressure_batch",
                kind,
                count,
                cylinder_pressure::<T>,
                cylinder_pressure_batch::<T>,
            )?;
        }
        Ok(())
    }

    #[test]
    #[ignore = "manual timing run; not a regression test"]
    fn measure_batches() -> Result<(), Box<dyn core::error::Error>> {
        writeln!(
            io::stdout().lock(),
            "| Function | Type | Elements | Kernel | Scalar loop ns/element | Batch ns/element |"
        )?;
        rows::<f32>("f32")?;
        rows::<f64>("f64")
    }

    #[test]
    fn benchmark_document_has_all_measurements() -> Result<(), Box<dyn core::error::Error>> {
        // Given the document, when its table is read, then each function has all three paths.
        let doc = std::fs::read_to_string("docs/benchmarks.md")?;
        assert!(
            doc.contains(
                "| Function | Type | Elements | Scalar loop | Scalar batch | SIMD batch |"
            )
        );
        let rows: Vec<_> = doc
            .lines()
            .filter(|line| {
                line.starts_with("| sphere_pressure_batch |")
                    || line.starts_with("| cylinder_pressure_batch |")
            })
            .collect();
        assert_eq!(rows.len(), 12);
        for name in ["sphere_pressure_batch", "cylinder_pressure_batch"] {
            for kind in ["f32", "f64"] {
                for count in [64, 1000, 100_000] {
                    let prefix = format!("| {name} | {kind} | {count} |");
                    let matching: Vec<_> = rows
                        .iter()
                        .filter(|line| line.starts_with(&prefix))
                        .collect();
                    assert_eq!(matching.len(), 1, "{prefix}");
                    for line in matching {
                        let cells: Vec<_> =
                            line.trim_matches('|').split('|').map(str::trim).collect();
                        assert_eq!(cells.len(), 6);
                        for value in cells.iter().skip(3) {
                            let ns: f64 = value.parse()?;
                            assert!(ns.is_finite() && ns > 0.0);
                        }
                    }
                }
            }
        }
        for command in [
            "cargo bench --offline --locked -j 2 --bench batch -- --test --ignored --nocapture",
            "cargo bench --offline --locked -j 2 --features simd --bench batch -- --test --ignored --nocapture",
        ] {
            assert!(doc.contains(command));
        }
        assert!(doc.contains("Processor family:") && doc.contains("Compiler:"));
        Ok(())
    }

    #[test]
    fn readme_explains_simd() -> Result<(), Box<dyn core::error::Error>> {
        // Given the README, when read, then it gives the feature setting and bit contract.
        let doc = std::fs::read_to_string("README.md")?;
        assert!(doc.contains("features = [\"simd\"]"));
        assert!(doc.contains("same bits as the scalar function"));
        assert!(doc.contains("sphere_pressure_batch") && doc.contains("cylinder_pressure_batch"));
        Ok(())
    }
}
