# Math::RiceMath::PlatesShells

This module calculates thin plate and shell mechanics. It calls a native C library through FFI::Platypus.

## Install

    cpanm Math::RiceMath::PlatesShells

If the registry does not have this version, build it from the source: see the [Perl install guide](../docs/perl.md#install) for the C library build steps.

Get the prebuilt C archive from https://github.com/ricemath/ricemath-plates-shells/releases.
Set `RICEMATH_PLATES_SHELLS_LIB` to the path of the shared library.

## Example

    use Math::RiceMath::PlatesShells qw(circular_uniform);
    my $out = circular_uniform({e => 2e11, h => 0.02, nu => 0.3}, 0, 1, 1000, 0);
    print $out->{w}, "\n";

See the [Perl API document](https://github.com/ricemath/ricemath-plates-shells/blob/HEAD/docs/perl.md).

Expanded plate loads: `annular_uniform_edges`, `annular_ring`,
`levy_edges_uniform`, `levy_edges_hydrostatic` and `levy_edges_point`.
Each has an `_f32` form. See [calls, units, limits and checked examples](../docs/perl.md#expanded-plate-loads).

Round plate under one force away from the centre: `circular_offcentre($plate, $edge, $a, $p, $c, [$r, $theta], $terms)`, with an `_f32` form. $edge is 0 (simply supported) or 1 (clamped). It returns a hash with `w`, `mr`, `mt` and `mrt`. See [the Perl API document](../docs/perl.md#circular_offcentre).

Series convergence helpers: `series_sum_st(max_terms, rel_tol, term)` and
`series_sum_aitken(max_terms, rel_tol, term)`. Pass a code reference for `term(k)`.
Both return a hash reference with `sum` and `terms`. They use double because the C library
has only double callbacks and no `_f32` exports for these helpers. Callback exceptions
are rethrown after C returns. See [checked examples](../docs/perl.md#series-convergence-helpers).
