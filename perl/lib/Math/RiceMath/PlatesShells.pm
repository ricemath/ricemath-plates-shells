package Math::RiceMath::PlatesShells;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

our $VERSION = '0.1.0';
our @EXPORT_OK;
my @functions = (
    [ circular_uniform   => 'rm_platesshells_circular_uniform',   [qw(plate edge a q r)],     5 ],
    [ annular_uniform    => 'rm_platesshells_annular_uniform',    [qw(plate edge a b q r)],   5 ],
    [ annular_inner_load => 'rm_platesshells_annular_inner_load', [qw(plate edge a b p r)],   5 ],
    [ circular_point     => 'rm_platesshells_circular_point',     [qw(plate edge a p r)],     5 ],
    [ circular_patch     => 'rm_platesshells_circular_patch',     [qw(plate edge a q c r)],   5 ],
    [ cylinder_edge      => 'rm_platesshells_cylinder_edge',      [qw(plate radius loads x)], 4 ],
    [ spherical_dome_weight => 'rm_platesshells_spherical_dome_weight', [qw(g radius phi)],   2 ],
    [ spherical_dome_snow   => 'rm_platesshells_spherical_dome_snow',   [qw(s radius phi)],   2 ],
    [ conical_roof_weight   => 'rm_platesshells_conical_roof_weight',   [qw(g alpha s)],      2 ],
);

for my $row (@functions) {
    for my $single ( 0, 1 ) {
        my ( $name, $c_name, $args, $shape ) = @{$row};
        my $suffix = $single ? '_f32' : q{};
        my $call;
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install names from the fixed API table.
        no strict 'refs';
        *{ $name . $suffix } = sub {
            require Math::RiceMath::PlatesShells::FFI;
            $call //= Math::RiceMath::PlatesShells::FFI::binding( $c_name . $suffix,
                $args, $shape, $single );
            return $call->(@_);
        };
        push @EXPORT_OK, $name . $suffix;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::PlatesShells - Thin plate and shell mechanics through the C library

=head1 SYNOPSIS

    use Math::RiceMath::PlatesShells qw(circular_uniform);
    my $out = circular_uniform({e => 2e11, h => 0.02, nu => 0.3}, 0, 1, 1000, 0);
    print $out->{w};

=head1 DESCRIPTION

Thin plate and shell mechanics, with consistent units and angles in radians.
A plate is a hash reference with e, h, nu. Edge is 0 (simply supported) or 1
(clamped). Loads is an array reference [m0, q0]. Results are hash references:
circular and annular calls return w, slope, mr, mt, shear; cylinder_edge returns
w, slope, mx, qx; dome and roof calls return n_meridian, n_hoop.
Unsuffixed functions use double precision; _f32 variants use single precision.
Functions are exported only on request.

=head1 FUNCTIONS

=head2 circular_uniform

C<circular_uniform(plate, edge, a, q, r)>.

=head2 circular_uniform_f32

Single precision version of C<circular_uniform> with the same arguments.

=head2 annular_uniform

C<annular_uniform(plate, edge, a, b, q, r)>.

=head2 annular_uniform_f32

Single precision version of C<annular_uniform> with the same arguments.

=head2 annular_inner_load

C<annular_inner_load(plate, edge, a, b, p, r)>.

=head2 annular_inner_load_f32

Single precision version of C<annular_inner_load> with the same arguments.

=head2 circular_point

C<circular_point(plate, edge, a, p, r)>.

=head2 circular_point_f32

Single precision version of C<circular_point> with the same arguments.

=head2 circular_patch

C<circular_patch(plate, edge, a, q, c, r)>.

=head2 circular_patch_f32

Single precision version of C<circular_patch> with the same arguments.

=head2 cylinder_edge

C<cylinder_edge(plate, radius, loads, x)>.

=head2 cylinder_edge_f32

Single precision version of C<cylinder_edge> with the same arguments.

=head2 spherical_dome_weight

C<spherical_dome_weight(g, radius, phi)>.

=head2 spherical_dome_weight_f32

Single precision version of C<spherical_dome_weight> with the same arguments.

=head2 spherical_dome_snow

C<spherical_dome_snow(s, radius, phi)>.

=head2 spherical_dome_snow_f32

Single precision version of C<spherical_dome_snow> with the same arguments.

=head2 conical_roof_weight

C<conical_roof_weight(g, alpha, s)>.

=head2 conical_roof_weight_f32

Single precision version of C<conical_roof_weight> with the same arguments.

=head1 ERRORS

Nonzero C statuses throw L<Math::RiceMath::PlatesShells::Error> subclasses:
InvalidInput, NullPointer, Panic or UnknownError. Each has status, kind,
kind_name, field, reason and position accessors and optional numeric details.
Each call owns its result and error detail. Missing library paths throw
LibraryNotFound. Set RICEMATH_PLATES_SHELLS_LIB to override the repository
release library. An incorrect argument count raises a Perl usage error.

=head1 LICENSE

Copyright (c) Kevin J. Rice.

Licensed under MIT OR Apache-2.0.

=cut
