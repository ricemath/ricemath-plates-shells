# C library

See [the C API page](../docs/c-api.md) for building and the full API.

## Number types

The plain functions take and give `double`; `_f32` takes and gives `float`.
The `_ratio` forms take `rm_ratio { int64_t num; int64_t den; }` for each real
input, including fields of a plate and elements of a fixed array. Their results
are the same double records as the plain calls: these index entries are rounded
forms, not exact formulas. Each ratio rounds once. A zero denominator or an
integer that double cannot represent is an error, with no output write.
The `_i64` forms take `int64_t` instead and give the same results as `_ratio`.
An `int32_t` enters `_i64` without loss. Use `_i64` because C silently changes
an `int64_t` to double, including integers above 2^53 that double cannot hold.
The library uses no allocation for these conversions. Counts remain `uint32_t`,
and edge codes remain `int32_t`. Angles are in radians.

For example, each call below returns status 0 and prints membrane forces 4 and 4:

```c
RmPlatesshellsResult2 out;
RmPlatesshellsResult2_f32 small;
rm_platesshells_sphere_pressure(4.0, 2.0, &out, NULL);
printf("%.0f %.0f\n", out.n_meridian, out.n_hoop);
rm_platesshells_sphere_pressure_f32(4.0f, 2.0f, &small, NULL);
printf("%.0f %.0f\n", (double)small.n_meridian, (double)small.n_hoop);
rm_platesshells_sphere_pressure_i64(4, 2, &out, NULL);
printf("%.0f %.0f\n", out.n_meridian, out.n_hoop);
rm_ratio pressure = {4, 1}, radius = {2, 1};
rm_platesshells_sphere_pressure_ratio(pressure, radius, &out, NULL);
printf("%.0f %.0f\n", out.n_meridian, out.n_hoop);
```

```text
4 4
4 4
4 4
4 4
```

The integer 9007199254740993 is refused by `_i64` and by `_ratio` with denominator
1. A float input above `FLT_MAX` becomes infinity before the `_f32` call and is
refused by the existing finite-input checks. The existing `_f32` arithmetic and
plain functions retain their results.

<!-- c-number-forms:begin -->
The following index entries have no C number forms because the present C binding
does not carry their inputs or results. This includes variable slices, callbacks
and records with no C layout. Fixed arrays and plate records in the present
binding use caller memory and stack conversion, with no library allocation.

The `_ratio` and `_i64` forms of `levy_edges_hydrostatic` are absent
because the index marks them `-`.

`sphere_pressure_batch`, `cylinder_pressure_batch`, `series_sum_st`, `series_sum_aitken`.
<!-- c-number-forms:end -->
