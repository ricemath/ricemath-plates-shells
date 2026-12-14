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
use version ();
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

my @manifest = grep { !/\AMETA[.](?:yml|json)\z/xms }
    map { ( split /\s+/xms, $_ )[0] }
    split /\n/xms, read_text( File::Spec->catfile( $dist, 'MANIFEST' ) );
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return $File::Find::prune = 1
                if -d $File::Find::name
                && $File::Find::name =~ m{/blib\z}xms;
            if ( -f $File::Find::name
                && $File::Find::name
                !~ m{/(?:META[.](?:yml|json)|MYMETA[.].*|Makefile|pm_to_blib)\z}xms )
            {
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
my $cargo_file = File::Spec->catfile( $dist, '..', 'Cargo.toml' );
if ( -f $cargo_file ) {
    my ($version) = read_text($cargo_file) =~ /^version \s* = \s* " ([^"]+) " /xms;
    ( my $have = $Math::RiceMath::PlatesShells::VERSION ) =~ s/\Av//xms;
    is( $have, $version, 'Version equals Cargo.toml' );
}
ok( version::is_strict($Math::RiceMath::PlatesShells::VERSION), 'Version is strict' );

done_testing();
