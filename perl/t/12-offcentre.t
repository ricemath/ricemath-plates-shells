#!/usr/bin/env perl
use strict;
use warnings;
use Test::More;
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::PlatesShells qw(circular_offcentre circular_offcentre_f32);

# Given the off-centre reference data, when each row is called, then it agrees at the Rust tolerance.
my $path = File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', 'circular_offcentre.tsv' );
if ( -f $path ) {
    open my $in, '<', $path or BAIL_OUT("cannot open $path");
    my @lines = <$in>;
    close $in or BAIL_OUT('close');
    my @fields = qw(w mr mt mrt);
    my ( $rows, $bad ) = ( 0, 0 );
    for my $line (@lines) {
        chomp $line;
        my @c = split /\t/xms, $line;
        next if $line =~ /\A\#/xms || $c[0] ne 'circular_offcentre';
        my @a     = split /,/xms, $c[3];
        my $plate = { e => $a[0], h => $a[1], nu => $a[2] };
        my $r     = circular_offcentre(
            $plate,
            $c[1] eq 'clamped' ? 1 : 0,
            @a[ 3 .. 5 ],
            [ @a[ 6, 7 ] ], $a[8]
        );
        my $got = $r->{ $fields[ $c[4] ] };
        my $eps = 2.220446049250313e-16;
        $bad++ if abs( $got - $c[6] ) > $c[8] * $eps * $c[7];
        $rows++;
    }
    is( $rows, 432, 'all reference rows are read' );
    is( $bad,  0,   'every row agrees at the tolerance of the Rust test' );
}
my $p = { e => 12, h => 1, nu => 0.3 };
my $f = circular_offcentre_f32( $p, 1, 1, 1, 0.5, [ 0.5, 1 ], 60 );
ok( $f->{w} > 0, 'single precision form works' );

# Given terms 0, when called, then the usual error is raised.
my $ok = eval { circular_offcentre( $p, 1, 1, 1, 0.5, [ 0.5, 1 ], 0 ); 1 };
ok( !$ok, 'terms 0 dies' );
like( "$@", qr/terms/xms, 'the error names terms' );
done_testing;
