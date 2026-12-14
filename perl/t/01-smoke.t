#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;

require Test2::V0;
Test2::V0->import();
require Math::RiceMath::PlatesShells;

# Given each platform name, when filenames are listed, then they match the platform.
is( [ Math::RiceMath::PlatesShells::library_filenames('MSWin32') ],
    [qw(ricemath_plates_shells_capi.dll libricemath_plates_shells_capi.dll)],
    'Windows names'
);
is( [ Math::RiceMath::PlatesShells::library_filenames('darwin') ],
    ['libricemath_plates_shells_capi.dylib'],
    'macOS name'
);
is( [ Math::RiceMath::PlatesShells::library_filenames('linux') ],
    ['libricemath_plates_shells_capi.so'],
    'Linux name'
);

# Given a missing override path, when the library is sought, then LibraryNotFound names the sources.
{
    local $ENV{RICEMATH_PLATES_SHELLS_LIB} = '/nonexistent/ricemath/lib.so';
    my $error = dies( sub { Math::RiceMath::PlatesShells::find_library() } );
    like( "$error", qr/RICEMATH_PLATES_SHELLS_LIB/xms, 'Error names the variable' );
    isa_ok( $error, ['Math::RiceMath::PlatesShells::Error::LibraryNotFound'] );
    my $releases = 'https://github.com/ricemath/ricemath-plates-shells/releases';
    like( "$error", qr/\Q$releases\E/xms, 'Error names the release URL' );
}

# Given a native library, when public functions run, then they return results.
my $found = eval { require FFI::Platypus; Math::RiceMath::PlatesShells::find_library() };
SKIP: {
    skip( 'no FFI::Platypus or native library installed', 2 ) if !defined $found;
    my $plate = { e => 2e11, h => 0.02, nu => 0.3 };
    my $out   = Math::RiceMath::PlatesShells::circular_uniform( $plate, 0, 1, 1000, 0 );
    ok( $out->{w} > 0, 'circular_uniform deflection is positive' );
    my $sphere = Math::RiceMath::PlatesShells::sphere_pressure( 1000, 2 );
    ok( defined $sphere->{n_hoop}, 'sphere_pressure has n_hoop' );
}

done_testing();
