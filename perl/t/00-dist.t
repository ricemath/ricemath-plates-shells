#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;

use Carp       qw(croak);
use Cwd        qw(abs_path);
use English    qw(-no_match_vars);
use File::Find qw(find);
use File::Spec;
use FindBin qw($Bin);

# Load at runtime so syntax checks also work without the optional test dependency.
require Test2::V0;
Test2::V0->import();

my $dist = abs_path( File::Spec->catdir( $Bin, '..' ) );

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

my @manifest = split /\n/xms, read_text( File::Spec->catfile( $dist, 'MANIFEST' ) );
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            if ( -f $File::Find::name ) {
                push @files, File::Spec->abs2rel( $File::Find::name, $dist );
            }
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every dist file exactly once' );
for my $file (@manifest) {
    ok( -f File::Spec->catfile( $dist, $file ), "Manifest file exists: $file" );
}

require Math::RiceMath::PlatesShells;
pass('Module loads');
my $cargo = read_text( File::Spec->catfile( $dist, '..', 'Cargo.toml' ) );
my ($version) = $cargo =~ /^version \s* = \s* " ([^"]+) " /xms;
is( $Math::RiceMath::PlatesShells::VERSION, $version, 'Version equals Cargo.toml' );

done_testing();
