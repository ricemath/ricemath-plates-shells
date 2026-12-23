package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::PlatesShells qw(sphere_pressure spherical_dome_weight circular_uniform);

my $plain = sphere_pressure( 7.1,                              2.3 );
my $u     = sphere_pressure( { value => 7.1, std_dev => 0.2 }, 2.3 );
is( $u->{n_hoop}{value}, $plain->{n_hoop}, 'value has the plain bits' );
ok( $u->{n_hoop}{std_dev} > 0, 'std_dev is positive' );
is( sphere_pressure( { value => 7.1, std_dev => 0 }, 2.3 )->{n_hoop}{std_dev}, 0, 'exact input' );
like( dies { sphere_pressure( { value => 7.1, std_dev => -1 }, 2.3 ) },
    qr/std_dev/xms, 'bad std_dev' );
like( dies { sphere_pressure( bless( {}, 'Uncertain' ), 2.3 ) },
    qr/correlations/xms, 'Uncertain object' );
my @warnings;
{
    local $SIG{__WARN__} = sub { push @warnings, @_ };
    my $r = spherical_dome_weight( 7.1, 2.3, { value => 0.001, std_dev => 0.01 } );
    ok( exists $r->{n_hoop}, 'full result near a limit' );
}
like( "@warnings", qr/near_limit:\ phi/xms, 'warning names the input' );
my $plate = { e => 12, h => 1, nu => 0.3 };
my $c     = circular_uniform( $plate, 1, 2, 3, 0.7 );
my $cu = circular_uniform( { e => { value => 12, std_dev => 0.0012 }, h => 1, nu => 0.3 }, 1, 2, 3,
    0.7 );
is( $cu->{w}{value}, $c->{w}, 'plate with a measured e: plain bits' );
ok( $cu->{w}{std_dev} > 0, 'plate with a measured e: std_dev' );
done_testing;
1;
