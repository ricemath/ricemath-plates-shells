package Math::RiceMath::PlatesShells;

use 5.020;
use strict;
use warnings;

use Cwd            qw(abs_path);
use Exporter       qw(import);
use File::Basename qw(dirname);
use File::Spec;

our $VERSION = 'v0.1.1';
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
    [   levy_simply_supported => 'rm_platesshells_levy_simply_supported',
        [qw(plate size q at terms)], 'Moments'
    ],
    [ levy_clamped => 'rm_platesshells_levy_clamped', [qw(plate size q at terms)],     'Moments' ],
    [ sphere_pressure    => 'rm_platesshells_sphere_pressure',    [qw(p radius)],      2 ],
    [ cylinder_pressure  => 'rm_platesshells_cylinder_pressure',  [qw(p radius)],      2 ],
    [ cone_pressure      => 'rm_platesshells_cone_pressure',      [qw(p alpha r0)],    2 ],
    [ ellipsoid_pressure => 'rm_platesshells_ellipsoid_pressure', [qw(p a b phi)],     2 ],
    [ torus_pressure     => 'rm_platesshells_torus_pressure',     [qw(p a r0 phi)],    2 ],
    [ navier_uniform => 'rm_platesshells_navier_uniform', [qw(plate size q at terms)], 'Moments' ],
    [   navier_patch => 'rm_platesshells_navier_patch',
        [qw(plate size q patch at terms)], 'Moments'
    ],
    [ navier_point => 'rm_platesshells_navier_point', [qw(plate size p load at terms)], 'Moments' ],
);

for my $row (@functions) {
    for my $single ( 0, 1 ) {
        my ( $name, $c_name, $args, $shape ) = @{$row};
        my $suffix = $single ? '_f32' : q{};
        my $public = $name . $suffix;
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install names from the fixed API table.
        no strict 'refs';
        *{$public} = sub {
            require Math::RiceMath::PlatesShells::FFI;
            my $call = Math::RiceMath::PlatesShells::FFI::binding( $c_name . $suffix,
                $args, $shape, $single );
            return $call->(@_);
        };
        push @EXPORT_OK, $name . $suffix;
    }
}

my $releases = 'https://github.com/ricemath/ricemath-plates-shells/releases';

sub library_filenames {
    my ($os) = @_;
    $os //= $^O;
    return qw(ricemath_plates_shells_capi.dll libricemath_plates_shells_capi.dll)
        if $os eq 'MSWin32';
    return ('libricemath_plates_shells_capi.dylib') if $os eq 'darwin';
    return ('libricemath_plates_shells_capi.so');
}

sub _not_found {
    my ($detail) = @_;
    require Math::RiceMath::PlatesShells::Error;
    return Math::RiceMath::PlatesShells::Error::LibraryNotFound->throw(
              message => 'Library not found: set RICEMATH_PLATES_SHELLS_LIB to the path of '
            . join( q{ or }, library_filenames() )
            . ". $detail Prebuilt archives: $releases" );
}

sub _first_in {
    my ( $dirs, $names ) = @_;
    for my $dir ( @{$dirs} ) {
        next if !defined $dir || $dir eq q{};
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub _path_dirs {
    my ($os) = @_;
    my $sep  = $os eq 'MSWin32' ? ';' : ':';
    my @vars = qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    push @vars, 'PATH' if $os eq 'MSWin32';
    return map { split /\Q$sep\E/xms, $ENV{$_} // q{} } @vars;
}

sub _alien_path {
    my $found = eval {
        require Alien::RiceMath;
        my @libs = grep { defined $_ && -f $_ } Alien::RiceMath->dynamic_libs;
        $libs[0];
    };
    return $found if defined $found && -f $found;
    return;
}

sub _checklib_path {
    my $found = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_plates_shells_capi' );
    };
    return $found if defined $found && -f $found;
    return;
}

sub find_library {
    my $os    = $^O;
    my @names = library_filenames($os);
    my $env   = $ENV{RICEMATH_PLATES_SHELLS_LIB};
    if ( defined $env && $env ne q{} ) {
        return $env if -f $env;
        return _not_found("RICEMATH_PLATES_SHELLS_LIB=$env does not exist.");
    }
    my $path = _alien_path();
    return $path if defined $path;
    my @share
        = map { File::Spec->catdir( $_, 'auto', 'share', 'dist', 'Math-RiceMath-PlatesShells' ) }
        grep { !ref } @INC;
    $path = _first_in( \@share, \@names );
    return $path if defined $path;
    $path = _checklib_path();
    return $path if defined $path;
    $path
        = _first_in( [ _path_dirs($os), qw(/usr/local/lib /usr/lib /opt/homebrew/lib) ], \@names );
    return $path if defined $path;
    my $root = abs_path(__FILE__);
    $root = dirname($root) for 1 .. 5;
    $path = _first_in( [ File::Spec->catdir( $root, 'target', 'release' ) ], \@names );
    return $path if defined $path;
    return _not_found('No native library was found.');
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

Use consistent units and radians. Plate is C<{e, h, nu}>; edge is 0 (simply
supported) or 1 (clamped); loads is C<[m0, q0]>. Results are hash references:
circular/annular: w, slope, mr, mt, shear; cylinder: w, slope, mx, qx;
dome/roof/membrane: n_meridian, n_hoop; rectangular plates: w, mx, my, mxy.
Size, at and load are C<[x, y]> pairs; patch is C<[xi, eta, u, v]>
(centre and side lengths). Levy uses y in C<[-b/2, b/2]>; Navier uses
y in C<[0, b]>. Terms is a positive unsigned 32-bit integer. Unsuffixed calls use double; _f32 uses float.
All exports are optional.

=head1 FUNCTIONS

=head2 circular_uniform, circular_uniform_f32

C<circular_uniform(plate, edge, a, q, r)>.

=head2 annular_uniform, annular_uniform_f32

C<annular_uniform(plate, edge, a, b, q, r)>.

=head2 annular_inner_load, annular_inner_load_f32

C<annular_inner_load(plate, edge, a, b, p, r)>.

=head2 circular_point, circular_point_f32

C<circular_point(plate, edge, a, p, r)>.

=head2 circular_patch, circular_patch_f32

C<circular_patch(plate, edge, a, q, c, r)>.

=head2 cylinder_edge, cylinder_edge_f32

C<cylinder_edge(plate, radius, loads, x)>.

=head2 spherical_dome_weight, spherical_dome_weight_f32

C<spherical_dome_weight(g, radius, phi)>.

=head2 spherical_dome_snow, spherical_dome_snow_f32

C<spherical_dome_snow(s, radius, phi)>.

=head2 conical_roof_weight, conical_roof_weight_f32

C<conical_roof_weight(g, alpha, s)>.

=head2 levy_simply_supported, levy_simply_supported_f32

C<levy_simply_supported(plate, size, q, at, terms)>.

=head2 levy_clamped, levy_clamped_f32

C<levy_clamped(plate, size, q, at, terms)>.

=head2 sphere_pressure, sphere_pressure_f32

C<sphere_pressure(p, radius)>.

=head2 cylinder_pressure, cylinder_pressure_f32

C<cylinder_pressure(p, radius)>.

=head2 cone_pressure, cone_pressure_f32

C<cone_pressure(p, alpha, r0)>.

=head2 ellipsoid_pressure, ellipsoid_pressure_f32

C<ellipsoid_pressure(p, a, b, phi)>.

=head2 torus_pressure, torus_pressure_f32

C<torus_pressure(p, a, r0, phi)>.

=head2 navier_uniform, navier_uniform_f32

C<navier_uniform(plate, size, q, at, terms)>.

=head2 navier_patch, navier_patch_f32

C<navier_patch(plate, size, q, patch, at, terms)>.

=head2 navier_point, navier_point_f32

C<navier_point(plate, size, p, load, at, terms)>.

=head1 ERRORS

Nonzero statuses throw L<Math::RiceMath::PlatesShells::Error> subclasses
InvalidInput, NullPointer, Panic or UnknownError with C detail accessors.
Missing libraries throw LibraryNotFound. RICEMATH_PLATES_SHELLS_LIB overrides
the repository release library. Wrong argument counts raise Perl usage errors.

=head1 LICENSE

Copyright (c) Kevin J. Rice.

Licensed under MIT OR Apache-2.0.

=cut
