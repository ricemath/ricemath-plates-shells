# Batch benchmarks

Measured on 2026-12-14. Processor family: Intel Xeon E5 v4 (Broadwell), x86-64.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
The SIMD build selected `avx2`, as reported by `batch_kernel()`.
NEON was not measured. These times do not predict ARM64 performance.

Times below are nanoseconds per element. Lower is better.
The scalar loop and scalar batch columns come from the build without `simd`.
The SIMD batch column comes from the build with `simd`.
Each cell is the median of seven timed loops. Before each measurement, the program
increases the repeat count until a loop takes at least 20 ms.
The program uses the optimized Cargo bench profile and the default target settings.
It does not set `target-cpu`, enable fused multiply-add, or change the library kernels.

| Function | Type | Elements | Scalar loop | Scalar batch | SIMD batch |
|---|---|---|---|---|---|
| sphere_pressure_batch | f32 | 64 | 10.910 | 12.184 | 12.408 |
| cylinder_pressure_batch | f32 | 64 | 11.647 | 11.090 | 10.543 |
| sphere_pressure_batch | f32 | 1000 | 12.783 | 11.737 | 11.587 |
| cylinder_pressure_batch | f32 | 1000 | 13.670 | 12.256 | 10.972 |
| sphere_pressure_batch | f32 | 100000 | 14.950 | 12.900 | 11.598 |
| cylinder_pressure_batch | f32 | 100000 | 14.195 | 12.086 | 12.988 |
| sphere_pressure_batch | f64 | 64 | 15.013 | 14.407 | 16.607 |
| cylinder_pressure_batch | f64 | 64 | 12.562 | 10.159 | 16.623 |
| sphere_pressure_batch | f64 | 1000 | 13.390 | 12.987 | 17.144 |
| cylinder_pressure_batch | f64 | 1000 | 14.236 | 13.312 | 17.496 |
| sphere_pressure_batch | f64 | 100000 | 15.066 | 15.983 | 16.741 |
| cylinder_pressure_batch | f64 | 100000 | 16.567 | 15.164 | 17.258 |

The gain is small and varies with the type and length. SIMD is slower for every
`f64` case in this run. It is also slower for some `f32` cases than the scalar batch.
There is no broad SIMD speed gain here. Input checks, result storage, dispatch, and
memory traffic are included in the times. They can limit the gain from vector math.
Processor load and clock changes can also affect these short measurements.

The inputs are valid and vary by element. Pressure is `1000 + (i % 97)`.
Radius is `0.25 + (i % 31) / 64`. Both types use the same values.
Allocation and input creation occur outside the timer.
All three paths write the full array of results. The timer includes the scalar
input checks or the public batch call, including its checks and dispatch.
`black_box` keeps the inputs and output visible to the measurement.
Error-heavy inputs may have different costs.
The batch results have the same bits as the scalar function for each element.
The feature changes the kernel, not the operation order or input rules.

To repeat from the repository root, run these commands with no extra `RUSTFLAGS`
and with `RICEMATH_PLATES_SHELLS_FORCE_SCALAR` unset:

```sh
rustc --version
nice -n 10 cargo bench --offline --locked -j 2 --bench batch -- --test --ignored --nocapture
nice -n 10 cargo bench --offline --locked -j 2 --features simd --bench batch -- --test --ignored --nocapture
```

The commands print both scalar loop and batch times and the selected kernel.
Check that the first command reports `scalar` and the second reports `avx2` or
`neon`. If both report `scalar`, no SIMD measurement was made.
Cargo's test harness runs the manual timing test in the bench profile.
The timing test is ignored during normal checks. There is no new dependency.

To check the table format and the README feature instructions without timing:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

`tools/gate.sh` runs this check. The check requires one row for each function,
type, and length, with three finite positive times and the repeat commands.
It does not use a time limit as a speed requirement.

## Plain scalar calls

Measured on 2026-12-23 from the unchanged scalar implementation, version 0.1.2.
These three common entry points represent the pressure-vessel and circular-plate
paths. Usage counts are not collected; this selection is not a measured popularity
ranking. Compiler: rustc 1.100.1, optimized Cargo bench profile, default target
settings, no extra features or target flags.

| Function | Type | Nanoseconds per call |
|---|---|---|
| sphere_pressure | f64 | 6.343 |
| cylinder_pressure | f64 | 9.141 |
| circular_uniform | f64 | 27.646 |

Run from the repository root:

```sh
nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls -- --test --ignored --nocapture
```

Each number is the median of seven loops, after doubling the call count until
one loop takes at least 20 ms. `black_box` protects each input and the full result.
The timer includes argument checks and result production, with no allocation.
The two pressure calls use pressure 1000 and radius 0.5. The circular call uses
`E=210e9`, `h=0.01`, `nu=0.3`, a clamped edge, `a=0.5`, `q=1000`, `r=0.2`.
Construction of the plate is outside the timer. All inputs are valid.
Timer and loop overhead are included. Load and clock changes affect these short
times, so they are observations, not performance guarantees or pass thresholds.
The manual timing test is ignored by normal checks. The bench document test
checks that each recorded value is finite and positive.
