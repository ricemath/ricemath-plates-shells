#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Carp  qw(croak);
use POSIX qw(HUGE_VAL);
require Test2::V0;
Test2::V0->import();
require Math::RiceMath::PlatesShells;

sub geometric {
    my ($ratio) = @_;
    my $term = 1;
    return sub { my $value = $term; $term *= $ratio; return $value; };
}

sub leibniz {
    my ($index) = @_;
    return ( $index % 2 ? -1 : 1 ) / ( 2 * $index + 1 );
}

# Given geometric terms, when each helper runs, then Rust's closed-form tolerance holds.
for my $name (qw(series_sum_st series_sum_aitken)) {
    my $call = Math::RiceMath::PlatesShells->can($name);
    ok( $call, "$name is available" );
    next if !$call;
    ok( scalar( grep { $_ eq $name } @Math::RiceMath::PlatesShells::EXPORT_OK ),
        "$name is exportable" );
    my $result = $call->( 500, 1e-12, geometric(0.5) );
    is( [ sort keys %{$result} ], [qw(sum terms)], "$name result keys" );
    ok( abs( $result->{sum} - 2 ) <= 1e-11, "$name geometric reference" );
    if ( $name eq 'series_sum_aitken' ) {
        is( $result->{terms}, 4, 'Aitken uses four terms' );
    }
    else {
        ok( $result->{terms} < 60, 'ST uses fewer than 60 terms' );
    }

    # Given bad limits, when a helper runs, then kind and field match Rust.
    for my $case (
        [ 100,  0,       'rel_tol' ],
        [ 100, -1e-6,    'rel_tol' ],
        [ 100, HUGE_VAL, 'rel_tol' ],
        [ 0,   1e-6,     'max_terms' ]
        )
    {
        my ( $limit, $tolerance, $field ) = @{$case};
        my $calls = 0;
        my $error = dies(
            sub {
                $call->( $limit, $tolerance, sub { $calls++; return 1; } );
            }
        );
        isa_ok( $error, ['Math::RiceMath::PlatesShells::Error::InvalidInput'] );
        is( [ $error->kind, $error->kind_name, $error->field ],
            [ 1,            'invalid_input',   $field ],
            "$name invalid $field"
        );
        is( $calls, 0, "$name validates before calling term" );
    }
    my $nonfinite = dies(
        sub {
            $call->( 10, 1e-6, sub { return HUGE_VAL; } );
        }
    );
    is( [ $nonfinite->kind, $nonfinite->field ], [ 1, 'term' ], "$name nonfinite term" );

    # Given a dying callback, when C returns, then the original object is rethrown once.
    my $failure = bless {}, 'SeriesFailure';
    my @indices;
    my $error = dies(
        sub {
            $call->(
                100, 1e-12,
                sub {
                    my ($k) = @_;
                    push @indices, $k;
                    croak $failure if $k == 2;
                    return 1;
                }
            );
        }
    );
    is( $error,    $failure,    "$name preserves exception object" );
    is( \@indices, [ 0, 1, 2 ], "$name stops on callback exception" );
    my $text = dies(
        sub {
            $call->( 10, 1e-6, sub { die "term failed\n"; } );
        }
    );
    is( $text,                                 "term failed\n", "$name preserves exception text" );
    is( $call->( 100, 1e-12, geometric(0.5) ), $result,         "$name works after exception" );
}

my $st = Math::RiceMath::PlatesShells->can('series_sum_st');
if ($st) {

    # Given Basel and Leibniz terms, when ST runs, then the Rust tail bounds hold.
    my $basel = $st->( 2_000_000, 1e-6, sub { my $j = $_[0] + 1; return 1 / ( $j * $j ); } );
    my $pi    = 4 * atan2( 1, 1 );
    ok( abs( $basel->{sum} - $pi * $pi / 6 ) < 1 / $basel->{terms}, 'ST Basel tail bound' );
    my $alternating = $st->( 10_000, 1e-3, \&leibniz );
    ok( abs( $alternating->{sum} - $pi / 4 ) <= 1 / ( 2 * $alternating->{terms} + 1 ),
        'ST Leibniz tail bound' );
    is( $st->( 5, 1e-9, sub { return 0; } ), { sum => 0, terms => 1 }, 'ST zero term' );
    my $error = dies( sub { $st->( 500, 1e-3, geometric(-2) ) } );
    is( [ $error->kind, $error->field ], [ 1, 'max_terms' ], 'ST exhausted limit' );
}
my $aitken = Math::RiceMath::PlatesShells->can('series_sum_aitken');
if ($aitken) {

    # Given alternating terms, when Aitken runs, then the Rust pi/4 bound holds.
    my $result = $aitken->( 10_000, 1e-9, \&leibniz );
    ok( abs( $result->{sum} - atan2( 1, 1 ) ) <= 1e-7, 'Aitken Leibniz reference' );
    ok( $result->{terms} < 10_000,                     'Aitken stops before the limit' );
    my $error = dies( sub { $aitken->( 2, 1e-6, geometric(0.5) ) } );
    is( [ $error->kind, $error->field ], [ 1, 'max_terms' ], 'Aitken needs three terms' );
    $error = dies(
        sub {
            $aitken->( 1000, 1e-12, sub { return 1 / ( $_[0] + 1 ); } );
        }
    );
    is( [ $error->kind, $error->field ], [ 1, 'max_terms' ], 'Aitken exhausted limit' );
}
done_testing();
