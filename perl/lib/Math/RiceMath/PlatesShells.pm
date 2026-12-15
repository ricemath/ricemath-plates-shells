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

Math::RiceMath::PlatesShells - Deflections, moments and forces in thin plates and shells

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::PlatesShells qw(circular_uniform navier_uniform sphere_pressure_f32);
    my $plate = { e => 2e11, h => 0.02, nu => 0.3 };
    my $circle = circular_uniform( $plate, 0, 1, 1000, 0 );
    printf "circular: w=%.15g mr=%.15g\n", $circle->{w}, $circle->{mr};
    my $rectangle = navier_uniform( $plate, [ 2, 3 ], 1000, [ 1, 1.5 ], 25 );
    printf "navier: w=%.15g mx=%.15g\n", $rectangle->{w}, $rectangle->{mx};
    my $sphere = sphere_pressure_f32( 1e5, 2 );
    printf "sphere_f32: meridian=%.6g hoop=%.6g\n", $sphere->{n_meridian}, $sphere->{n_hoop};

=head1 DESCRIPTION

This library calculates deflections, slopes, moments and shear forces in thin plates.
It also calculates membrane forces in thin shells and edge bending of a long cylinder.
It uses linear elastic, isotropic material and small deflections.
It calls the verified Rust core through the ricemath-plates-shells-capi C shared
library via L<FFI::Platypus>. The Perl binding has no mechanics formulas.
Use one consistent unit system. Give angles in radians.
Get prebuilt native binaries at
L<https://github.com/ricemath/ricemath-plates-shells/releases>.
Set C<RICEMATH_PLATES_SHELLS_LIB> to select a shared library by its full path.

=head1 INSTALLATION

Install the prebuilt ricemath-plates-shells-capi shared library from
L<https://github.com/ricemath/ricemath-plates-shells/releases>.
Set C<RICEMATH_PLATES_SHELLS_LIB> to its full path, or install it in a system library path.
Then install the Perl module:

    cpanm Math::RiceMath::PlatesShells

Use Perl 5.20 or later and FFI::Platypus 2.00 or later.
C<cpanm> installs FFI::Platypus for you. The CPAN distribution does not bundle the C library.
To build that library from a checkout, run:

    cargo build --release -p ricemath-plates-shells-capi

The loader also checks optional Alien::RiceMath, distribution share directories,
optional FFI::CheckLib, environment library paths and common system directories.
In a checkout it checks C<target/release> last.
The library loads on the first calculation call.
Importing this module does not need the native library.

=head1 EXPORTS

Nothing is exported by default. Import names from C<@EXPORT_OK>:

    use Math::RiceMath::PlatesShells qw(circular_uniform sphere_pressure);

All functions below are in C<@EXPORT_OK>.
The unsuffixed form uses C<double>. The C<_f32> form uses C<float>.
C<find_library> and C<library_filenames> are loader helpers, not optional exports.

=head1 FUNCTIONS

All arguments are positional. All physical numeric inputs must be finite.
C<plate> is a hash reference C<{ e => E, h => h, nu => nu }>.
Young's modulus C<e> and thickness C<h> must be positive.
Poisson's ratio C<nu> is in (-1, 0.5]. Computed rigidity must be finite and positive.
C<edge> is 0 for a simply supported rim or 1 for a clamped rim.
Give fixed arrays as array references of the stated lengths.
Results are new hash references of ordinary Perl numbers.
Deflection follows the sign of the load. Membrane tension is positive.
A negative membrane force is compression. Result units follow the input units.
Series calls return the requested partial sum. They have no automatic convergence rule.

Each function can throw C<Math::RiceMath::PlatesShells::Error::InvalidInput>
for an invalid plate, a nonfinite input, a domain violation or a checked numeric failure.
The C<field> and C<reason> accessors identify the problem.
The other shared failures are in L</ERRORS>.
Examples below use C<$plate = { e => 210e9, h => 0.02, nu => 0.3 }> where needed.
Import the function before you run its example.

=head2 circular_uniform

Tells you how a solid round plate bends when the same pressure pushes on all of it.

C<circular_uniform( plate, edge, a, q, r )>.

C<a> is the radius and must be positive. C<q> is finite pressure. C<r> is in [0, a].

Returns a hash reference with C<w> (deflection), C<slope>, C<mr> (radial moment), C<mt>
(tangential moment) and C<shear> (shear force).

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = circular_uniform( $plate, 0, 1.5, 10000, 0.5 );
    print $result->{w}, "\n";

=head2 circular_uniform_f32

Single precision form of L</circular_uniform>. It has the same call arguments, domains, result
hash keys and errors. Inputs and results use C<float> rounding.

    my $result = circular_uniform_f32( $plate, 0, 1.5, 10000, 0.5 );
    print $result->{w}, "\n";

=head2 circular_point

Tells you how a solid round plate bends when one force pushes on its centre.

C<circular_point( plate, edge, a, p, r )>.

C<a> is the positive radius. C<p> is the finite total force at the centre. C<r> is in (0, a].
The centre is singular and is excluded.

Returns a hash reference with C<w> (deflection), C<slope>, C<mr> (radial moment), C<mt>
(tangential moment) and C<shear> (shear force).

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = circular_point( $plate, 0, 1.5, 5000, 0.5 );
    print $result->{w}, "\n";

=head2 circular_point_f32

Single precision form of L</circular_point>. It has the same call arguments, domains, result
hash keys and errors. Inputs and results use C<float> rounding.

    my $result = circular_point_f32( $plate, 0, 1.5, 5000, 0.5 );
    print $result->{w}, "\n";

=head2 circular_patch

Tells you how a solid round plate bends when a pressure pushes on a disk at its centre only.

C<circular_patch( plate, edge, a, q, c, r )>.

C<a> is the positive plate radius. C<q> is finite pressure on the central disk. Its radius C<c>
is in (0, a]. C<r> is in [0, a].

Returns a hash reference with C<w> (deflection), C<slope>, C<mr> (radial moment), C<mt>
(tangential moment) and C<shear> (shear force).

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = circular_patch( $plate, 1, 1.5, 10000, 0.4, 0.5 );
    print $result->{w}, "\n";

=head2 circular_patch_f32

Single precision form of L</circular_patch>. It has the same call arguments, domains, result
hash keys and errors. Inputs and results use C<float> rounding.

    my $result = circular_patch_f32( $plate, 1, 1.5, 10000, 0.4, 0.5 );
    print $result->{w}, "\n";

=head2 annular_uniform

Tells you how a flat ring (a round plate with a round hole) bends when the same pressure pushes
on all of it.

C<annular_uniform( plate, edge, a, b, q, r )>.

C<a> is the positive outer radius. C<b> is the inner radius in (0, a). C<q> is finite pressure.
C<r> is in [b, a]. The inner edge is free. C<edge> sets the outer support.

Returns a hash reference with C<w> (deflection), C<slope>, C<mr> (radial moment), C<mt>
(tangential moment) and C<shear> (shear force).

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = annular_uniform( $plate, 0, 1.5, 0.3, 10000, 0.8 );
    print $result->{w}, "\n";

=head2 annular_uniform_f32

Single precision form of L</annular_uniform>. It has the same call arguments, domains, result
hash keys and errors. Inputs and results use C<float> rounding.

    my $result = annular_uniform_f32( $plate, 0, 1.5, 0.3, 10000, 0.8 );
    print $result->{w}, "\n";

=head2 annular_inner_load

Tells you how a flat ring bends when a line load pulls or pushes along its inner edge.

C<annular_inner_load( plate, edge, a, b, p, r )>.

C<a> is the positive outer radius. C<b> is the inner radius in (0, a). C<p> is the finite total
force on the inner edge, not force per length. C<r> is in [b, a]. The inner edge is free.
C<edge> sets the outer support.

Returns a hash reference with C<w> (deflection), C<slope>, C<mr> (radial moment), C<mt>
(tangential moment) and C<shear> (shear force).

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = annular_inner_load( $plate, 0, 1.5, 0.3, 500, 0.8 );
    print $result->{w}, "\n";

=head2 annular_inner_load_f32

Single precision form of L</annular_inner_load>. It has the same call arguments, domains, result
hash keys and errors. Inputs and results use C<float> rounding.

    my $result = annular_inner_load_f32( $plate, 0, 1.5, 0.3, 500, 0.8 );
    print $result->{w}, "\n";

=head2 cylinder_edge

Tells you how the wall of a long thin pipe bends near its end when a turning effort and a
cutting force act on that end.

C<cylinder_edge( plate, radius, loads, x )>.

C<plate> describes the wall material and thickness. C<radius> is positive. C<loads> is C<[m0,
q0]>: finite end moment and shear per unit circumference. C<x> is the nonnegative distance from
the loaded end.

Returns a hash reference with C<w> (deflection), C<slope>, C<mx> (bending moment) and C<qx>
(shear force). The bending decays with distance x.

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = cylinder_edge( $plate, 1, [ 100, 50 ], 0.2 );
    print $result->{w}, "\n";

=head2 cylinder_edge_f32

Single precision form of L</cylinder_edge>. It has the same call arguments, domains, result hash
keys and errors. Inputs and results use C<float> rounding.

    my $result = cylinder_edge_f32( $plate, 1, [ 100, 50 ], 0.2 );
    print $result->{w}, "\n";

=head2 spherical_dome_weight

Tells you the forces in the skin of a round dome that carries only its own weight.

C<spherical_dome_weight( g, radius, phi )>.

C<g> is finite weight per area of dome skin. Downward weight is positive. C<radius> is positive.
C<phi> is the angle from the top in [0, pi).

Returns a hash reference with C<n_meridian> and C<n_hoop>, the membrane forces per unit length.
For a cylinder, C<n_meridian> is the axial force.

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = spherical_dome_weight( 1000, 10, 0.5 );
    print $result->{n_hoop}, "\n";

=head2 spherical_dome_weight_f32

Single precision form of L</spherical_dome_weight>. It has the same call arguments, domains,
result hash keys and errors. Inputs and results use C<float> rounding.

    my $result = spherical_dome_weight_f32( 1000, 10, 0.5 );
    print $result->{n_hoop}, "\n";

=head2 spherical_dome_snow

Tells you the forces in the skin of a round dome that carries a load such as snow. The load is
given on each area of the ground below the dome.

C<spherical_dome_snow( s, radius, phi )>.

C<s> is finite load per area of ground. C<radius> is positive. C<phi> is the angle from the top
in [0, pi/2].

Returns a hash reference with C<n_meridian> and C<n_hoop>, the membrane forces per unit length.
For a cylinder, C<n_meridian> is the axial force.

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = spherical_dome_snow( 800, 10, 0.5 );
    print $result->{n_hoop}, "\n";

=head2 spherical_dome_snow_f32

Single precision form of L</spherical_dome_snow>. It has the same call arguments, domains,
result hash keys and errors. Inputs and results use C<float> rounding.

    my $result = spherical_dome_snow_f32( 800, 10, 0.5 );
    print $result->{n_hoop}, "\n";

=head2 conical_roof_weight

Tells you the forces in the skin of a cone-shaped roof that carries only its own weight.

C<conical_roof_weight( g, alpha, s )>.

C<g> is finite weight per area of roof skin. C<alpha> is the half angle at the tip in [0, pi/2).
C<s> is the nonnegative distance from the tip along the roof surface.

Returns a hash reference with C<n_meridian> and C<n_hoop>, the membrane forces per unit length.
For a cylinder, C<n_meridian> is the axial force.

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = conical_roof_weight( 1000, 0.5, 4 );
    print $result->{n_hoop}, "\n";

=head2 conical_roof_weight_f32

Single precision form of L</conical_roof_weight>. It has the same call arguments, domains,
result hash keys and errors. Inputs and results use C<float> rounding.

    my $result = conical_roof_weight_f32( 1000, 0.5, 4 );
    print $result->{n_hoop}, "\n";

=head2 levy_simply_supported

Tells you how a rectangular plate bends under an even pressure when all four edges rest on
supports. It gives the same answer as `navier_uniform` and uses a shorter series.

C<levy_simply_supported( plate, size, q, at, terms )>.

C<size> is C<[a, b]> with positive side lengths. C<q> is finite pressure. C<at> is C<[x, y]>
with x in [0, a] and y in [-b/2, b/2]. All edges are simply supported. C<terms> is an integer in
[1, 4294967295].

Returns a hash reference with C<w> (deflection), C<mx> and C<my> (moments), and C<mxy> (twisting
moment).

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = levy_simply_supported( $plate, [ 2, 3 ], 1000, [ 1, 0.5 ], 25 );
    print $result->{w}, "\n";

=head2 levy_simply_supported_f32

Single precision form of L</levy_simply_supported>. It has the same call arguments, domains,
result hash keys and errors. Inputs and results use C<float> rounding.

    my $result = levy_simply_supported_f32( $plate, [ 2, 3 ], 1000, [ 1, 0.5 ], 25 );
    print $result->{w}, "\n";

=head2 levy_clamped

Tells you how a rectangular plate bends under an even pressure when two opposite edges rest on
supports and the other two are held fixed.

C<levy_clamped( plate, size, q, at, terms )>.

C<size> is C<[a, b]> with positive side lengths. C<q> is finite pressure. C<at> is C<[x, y]>
with x in [0, a] and y in [-b/2, b/2]. The edges at y = -b/2 and y = b/2 are clamped. The other
edges are simply supported. C<terms> is an integer in [1, 4294967295].

Returns a hash reference with C<w> (deflection), C<mx> and C<my> (moments), and C<mxy> (twisting
moment).

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = levy_clamped( $plate, [ 2, 3 ], 1000, [ 1, 0.5 ], 25 );
    print $result->{w}, "\n";

=head2 levy_clamped_f32

Single precision form of L</levy_clamped>. It has the same call arguments, domains, result hash
keys and errors. Inputs and results use C<float> rounding.

    my $result = levy_clamped_f32( $plate, [ 2, 3 ], 1000, [ 1, 0.5 ], 25 );
    print $result->{w}, "\n";

=head2 sphere_pressure

Tells you the pull in the wall of a thin ball when the gas or liquid inside pushes out.

C<sphere_pressure( p, radius )>.

C<p> is finite internal pressure. C<radius> is the positive sphere radius. The two membrane
forces are equal.

Returns a hash reference with C<n_meridian> and C<n_hoop>, the membrane forces per unit length.
For a cylinder, C<n_meridian> is the axial force.

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = sphere_pressure( 100000.0, 2 );
    print $result->{n_hoop}, "\n";

=head2 sphere_pressure_f32

Single precision form of L</sphere_pressure>. It has the same call arguments, domains, result
hash keys and errors. Inputs and results use C<float> rounding.

    my $result = sphere_pressure_f32( 100000.0, 2 );
    print $result->{n_hoop}, "\n";

=head2 cylinder_pressure

Tells you the pull in the wall of a long closed pipe or tank when the pressure inside pushes
out.

C<cylinder_pressure( p, radius )>.

C<p> is finite internal pressure. C<radius> is the positive cylinder radius. The cylinder has
closed ends. The hoop force is twice the axial force.

Returns a hash reference with C<n_meridian> and C<n_hoop>, the membrane forces per unit length.
For a cylinder, C<n_meridian> is the axial force.

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = cylinder_pressure( 100000.0, 2 );
    print $result->{n_hoop}, "\n";

=head2 cylinder_pressure_f32

Single precision form of L</cylinder_pressure>. It has the same call arguments, domains, result
hash keys and errors. Inputs and results use C<float> rounding.

    my $result = cylinder_pressure_f32( 100000.0, 2 );
    print $result->{n_hoop}, "\n";

=head2 cone_pressure

Tells you the pull in the wall of a thin cone when the pressure inside pushes out.

C<cone_pressure( p, alpha, r0 )>.

C<p> is finite internal pressure. C<alpha> is the half angle at the tip in [0, pi/2). C<r0> is
the positive radius of the ring where the result is needed.

Returns a hash reference with C<n_meridian> and C<n_hoop>, the membrane forces per unit length.
For a cylinder, C<n_meridian> is the axial force.

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = cone_pressure( 100000.0, 0.5, 1.2 );
    print $result->{n_hoop}, "\n";

=head2 cone_pressure_f32

Single precision form of L</cone_pressure>. It has the same call arguments, domains, result hash
keys and errors. Inputs and results use C<float> rounding.

    my $result = cone_pressure_f32( 100000.0, 0.5, 1.2 );
    print $result->{n_hoop}, "\n";

=head2 ellipsoid_pressure

Tells you the pull in the wall of a thin egg-shaped shell when the pressure inside pushes out.

C<ellipsoid_pressure( p, a, b, phi )>.

C<p> is finite internal pressure. C<a> is the positive equatorial radius. C<b> is the positive
half height. C<phi> is the angle between the wall normal and the axis in [0, pi].

Returns a hash reference with C<n_meridian> and C<n_hoop>, the membrane forces per unit length.
For a cylinder, C<n_meridian> is the axial force.

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = ellipsoid_pressure( 100000.0, 2, 1, 0.7 );
    print $result->{n_hoop}, "\n";

=head2 ellipsoid_pressure_f32

Single precision form of L</ellipsoid_pressure>. It has the same call arguments, domains, result
hash keys and errors. Inputs and results use C<float> rounding.

    my $result = ellipsoid_pressure_f32( 100000.0, 2, 1, 0.7 );
    print $result->{n_hoop}, "\n";

=head2 torus_pressure

Tells you the pull in the wall of a thin ring-shaped tube, like a tyre or a donut, when the
pressure inside pushes out.

C<torus_pressure( p, a, r0, phi )>.

C<p> is finite internal pressure. C<a> is the positive tube radius. C<r0> is the radius from the
ring axis to the tube centre and must exceed a. C<phi> is any finite angle around the tube.

Returns a hash reference with C<n_meridian> and C<n_hoop>, the membrane forces per unit length.
For a cylinder, C<n_meridian> is the axial force.

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = torus_pressure( 100000.0, 0.5, 2, 0.7 );
    print $result->{n_hoop}, "\n";

=head2 torus_pressure_f32

Single precision form of L</torus_pressure>. It has the same call arguments, domains, result
hash keys and errors. Inputs and results use C<float> rounding.

    my $result = torus_pressure_f32( 100000.0, 0.5, 2, 0.7 );
    print $result->{n_hoop}, "\n";

=head2 navier_uniform

Tells you how a rectangular plate bends when the same pressure pushes on all of it and all four
edges rest on supports.

C<navier_uniform( plate, size, q, at, terms )>.

C<size> is C<[a, b]> with positive side lengths. C<q> is finite pressure. C<at> is C<[x, y]>
with x in [0, a] and y in [0, b]. All edges are simply supported. C<terms> is an integer in [1,
4294967295].

Returns a hash reference with C<w> (deflection), C<mx> and C<my> (moments), and C<mxy> (twisting
moment).

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = navier_uniform( $plate, [ 2, 3 ], 1000, [ 1, 1.5 ], 25 );
    print $result->{w}, "\n";

=head2 navier_uniform_f32

Single precision form of L</navier_uniform>. It has the same call arguments, domains, result
hash keys and errors. Inputs and results use C<float> rounding.

    my $result = navier_uniform_f32( $plate, [ 2, 3 ], 1000, [ 1, 1.5 ], 25 );
    print $result->{w}, "\n";

=head2 navier_patch

Tells you how a rectangular plate bends when a pressure pushes on a smaller rectangle of it and
all four edges rest on supports.

C<navier_patch( plate, size, q, patch, at, terms )>.

C<size> is C<[a, b]> with positive side lengths. C<q> is finite pressure on the patch. C<patch>
is C<[xi, eta, u, v]>: centre and full side lengths. The sides u and v must be positive. The
whole patch must be inside the plate. C<at> is C<[x, y]> with x in [0, a] and y in [0, b]. All
edges are simply supported. C<terms> is an integer in [1, 4294967295].

Returns a hash reference with C<w> (deflection), C<mx> and C<my> (moments), and C<mxy> (twisting
moment).

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = navier_patch( $plate, [ 2, 3 ], 1000, [ 1, 1.5, 0.5, 0.4 ], [ 1, 1.5 ], 25 );
    print $result->{w}, "\n";

=head2 navier_patch_f32

Single precision form of L</navier_patch>. It has the same call arguments, domains, result hash
keys and errors. Inputs and results use C<float> rounding.

    my $result = navier_patch_f32( $plate, [ 2, 3 ], 1000, [ 1, 1.5, 0.5, 0.4 ], [ 1, 1.5 ], 25 );
    print $result->{w}, "\n";

=head2 navier_point

Tells you how a rectangular plate bends when one force pushes on a single spot and all four
edges rest on supports.

C<navier_point( plate, size, p, load, at, terms )>.

C<size> is C<[a, b]> with positive side lengths. C<p> is finite total force. C<load> and C<at>
are C<[x, y]> with x in [0, a] and y in [0, b]. All edges are simply supported. C<terms> is an
integer in [1, 4294967295]. Use more terms near the load.

Returns a hash reference with C<w> (deflection), C<mx> and C<my> (moments), and C<mxy> (twisting
moment).

Throws C<InvalidInput> if these limits fail. See L</ERRORS> for shared failures.

    my $result = navier_point( $plate, [ 2, 3 ], 5000, [ 1, 1.5 ], [ 0.8, 1.2 ], 25 );
    print $result->{w}, "\n";

=head2 navier_point_f32

Single precision form of L</navier_point>. It has the same call arguments, domains, result hash
keys and errors. Inputs and results use C<float> rounding.

    my $result = navier_point_f32( $plate, [ 2, 3 ], 5000, [ 1, 1.5 ], [ 0.8, 1.2 ], 25 );
    print $result->{w}, "\n";

=head1 ERRORS

Catch a failed call with C<eval>. Save C<$@> at once. Use C<< $error->isa >>
to check the class. The following classes inherit from
L<Math::RiceMath::PlatesShells::Error>:

=over 4

=item * C<Math::RiceMath::PlatesShells::Error::InvalidInput>

A core input check fails. Correct the argument named by C<field>.

=item * C<Math::RiceMath::PlatesShells::Error::NullPointer>

The C boundary receives a required null pointer.

=item * C<Math::RiceMath::PlatesShells::Error::Panic>

The C boundary catches a Rust panic.

=item * C<Math::RiceMath::PlatesShells::Error::UnknownError>

The C library reports an unknown error. Unrecognized kinds also use this class.

=item * C<Math::RiceMath::PlatesShells::Error::LibraryNotFound>

Library discovery finds no file, or the explicit override path does not exist.
It has a message and no numeric details.

=item * C<Math::RiceMath::PlatesShells::Error::Ok>

The detail decoder can represent a successful C status with this class.
A successful calculation does not throw it.

=back

C<status> is the full C status. C<kind> and C<kind_name> give its kind and name.
C<field> and C<reason> give the invalid argument and the reason.
C<position> is the argument index from zero; -1 means unknown.
C<expected>, C<found>, C<index>, C<expected_value> and C<found_value>
return numeric details, or C<undef> when not set.
An invalid plate field has the position of C<plate>.
The fields C<m0> and C<q0> have the position of C<loads>.
C<message> gives the text used when the object becomes a string.
C<throw> raises an instance from named fields.
C<from_detail> constructs an object from a C detail record.

Wrong argument counts raise a Perl usage error.
FFI loading or conversion can also raise Perl errors.

    my $ok = eval { sphere_pressure( 1e5, -2 ); 1 };
    my $error = $@;
    if ( !$ok && ref $error && $error->isa('Math::RiceMath::PlatesShells::Error::InvalidInput') ) {
        print $error->field, ': ', $error->reason, "\n";
    }

=head1 NUMBER TYPES AND ACCURACY

Names without a suffix use C<double> (64 bits).
Names ending in C<_f32> use C<float> (32 bits).
Perl gives and takes ordinary numbers in both cases.
Use the double form when you can. Counts and edge codes stay integers.
C<terms> is an unsigned 32-bit integer from 1 through 4294967295.
C<edge> is the integer 0 or 1. Supply these integer values exactly.
There is no arbitrary precision integer or decimal string interface.
A numeric string passed through FFI does not preserve arbitrary precision.
Physical values use the selected floating point type and its rounding.

The reference calculations use 60 digits for the same formulas and partial sums.
The largest measured difference is 80.20 units of rounding for float64
and 58.97 for float32. These are measured test results, not a bound for all inputs.
Each reference row has its own limit C<|y - o| <= k * eps * scale>.
Here C<eps> is the rounding unit of the type.
The Perl results keep the C library results bit for bit in both precisions.
Series accuracy refers to the requested partial sum, not the infinite series.

=head1 SEE ALSO

L<Math::RiceMath::PlatesShells::Error>, L<Math::RiceMath::PlatesShells::FFI>,
L<FFI::Platypus>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-plates-shells/blob/HEAD/docs/perl.md>,
L<https://github.com/ricemath/ricemath-plates-shells/blob/HEAD/docs/c-api.md>,
and L<https://ricemath.com/>.

=head1 SUPPORT

Report problems at L<https://github.com/ricemath/ricemath-plates-shells/issues>.
Read the module page at L<https://metacpan.org/pod/Math::RiceMath::PlatesShells>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.
Licensed under MIT OR Apache-2.0, at your option.
See the LICENSE file in this distribution.
L<https://justanyone.com> is the home page of Kevin J. Rice.

=cut
