#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use POSIX qw(HUGE_VAL);
use Carp  qw(croak);
require Test2::V0;
Test2::V0->import();
require Math::RiceMath::PlatesShells;

sub geometric {
    my ($ratio) = @_;
    my $term = 1;
    return sub { my $value = $term; $term *= $ratio; return $value; };
}

sub leibniz {
    my ($k) = @_;
    return ( $k % 2 ? -1 : 1 ) / ( 2 * $k + 1 );
}

# Given double reference cases from tests/convergence.rs, when bound, then sums meet its bounds.
for my $name (qw(series_sum_st series_sum_aitken)) {
    my $call = Math::RiceMath::PlatesShells->can($name);
    ok( $call,                                                "$name is available" );
    ok( !Math::RiceMath::PlatesShells->can( $name . '_f32' ), "$name has no f32 variant" );
    ok( !grep( { $_ eq $name . '_f32' } @Math::RiceMath::PlatesShells::EXPORT_OK ),
        "$name f32 is not exported" );
    next if !$call;
    my $out = $call->( $name eq 'series_sum_st' ? 500 : 100, 1e-12, geometric(0.5) );
    is( [ sort keys %{$out} ], [qw(sum terms)], "$name result keys" );
    ok( abs( $out->{sum} - 2 ) <= 1e-11, "$name geometric closed form" );

    if ( $name eq 'series_sum_st' ) {
        ok( $out->{terms} < 60, 'ST geometric term bound' );
    }
    else {
        is( $out->{terms}, 4, 'Aitken geometric uses four terms' );
    }

    # Given invalid inputs, when called, then the Rust kind and argument name survive C.
    for my $case (
        [ 10,                                0,         'rel_tol' ],
        [ 10,                               -1e-6,      'rel_tol' ],
        [ 10,                               HUGE_VAL(), 'rel_tol' ],
        [ $name eq 'series_sum_st' ? 0 : 2, 1e-6,       'max_terms' ]
        )
    {
        my ( $max, $tol, $field ) = @{$case};
        my $error = dies( sub { $call->( $max, $tol, geometric(0.5) ) } );
        isa_ok( $error, ['Math::RiceMath::PlatesShells::Error::InvalidInput'] );
        is( [ $error->kind, $error->kind_name, $error->field ],
            [ 1,            'invalid_input',   $field ],
            "$name invalid $field"
        );
    }
    for my $max ( -1, 1.5, 4294967296, HUGE_VAL() ) {
        my $error = dies( sub { $call->( $max, 1e-6, geometric(0.5) ) } );
        isa_ok( $error, ['Math::RiceMath::PlatesShells::Error::InvalidInput'] );
        is( [ $error->kind_name, $error->field ],
            [ 'invalid_input',   'max_terms' ],
            "$name rejects uint32 conversion loss"
        );
    }
    my $error = dies(
        sub {
            $call->( 10, 1e-6, sub { return HUGE_VAL(); } );
        }
    );
    is( [ $error->kind_name, $error->field ], [ 'invalid_input', 'term' ], "$name nonfinite term" );
    $error = dies(
        sub {
            $call->( 3, 1e-12, sub { return 1; } );
        }
    );
    is( [ $error->kind_name, $error->field ],
        [ 'invalid_input',   'max_terms' ],
        "$name exhausted limit"
    );

    $error = dies(
        sub {
            $call->( 10, 1e-12, sub { return 1e308; } );
        }
    );
    is( [ $error->kind_name, $error->field ],
        [ 'invalid_input',   'sum' ],
        "$name detects running sum overflow"
    );

    # Given a dying callback, when C returns, then the original exception is rethrown once.
    my $failure = bless {}, 'SeriesCallbackFailure';
    my $calls   = 0;
    $error = dies(
        sub {
            $call->( 100, 1e-12, sub { $calls++; croak $failure; } );
        }
    );
    is( $error, $failure, "$name preserves exception object" );
    is( $calls, 1,        "$name stops after callback failure" );
    is( dies(
            sub {
                $call->(
                    10, 1e-6,
                    sub {
                        ## no critic (ErrorHandling::RequireCarping) -- Verify a caller die is preserved verbatim across C.
                        die "term failed\n";
                    }
                );
            }
        ),
        "term failed\n",
        "$name preserves exception text"
    );
    is( $call->( 100, 1e-12, geometric(0.5) )->{sum} > 1, 1, "$name works after callback failure" );

    # Given a nested helper call, when the outer callback resumes, then its context survives.
    my $term = geometric(0.5);
    $out = $call->(
        100, 1e-12,
        sub {
            my $inner = $call->( 100, 1e-12, geometric(0.5) );
            return $term->() * $inner->{sum} / 2;
        }
    );
    ok( abs( $out->{sum} - 2 ) <= 1e-11, "$name nested calls" );
}

if (   Math::RiceMath::PlatesShells->can('series_sum_st')
    && Math::RiceMath::PlatesShells->can('series_sum_aitken') )
{
    my $pi  = 4 * atan2 1, 1;
    my $out = Math::RiceMath::PlatesShells::series_sum_st( 2_000_000, 1e-6,
        sub { my ($k) = @_; return 1 / ( ( $k + 1 ) * ( $k + 1 ) ); } );
    ok( abs( $out->{sum} - $pi * $pi / 6 ) < 1 / $out->{terms}, 'ST Basel tail bound' );
    $out = Math::RiceMath::PlatesShells::series_sum_st( 10_000, 1e-3, \&leibniz );
    ok( abs( $out->{sum} - $pi / 4 ) <= 1 / ( 2 * $out->{terms} + 1 ), 'ST Leibniz bound' );
    $out = Math::RiceMath::PlatesShells::series_sum_aitken( 10_000, 1e-9, \&leibniz );
    ok( abs( $out->{sum} - $pi / 4 ) <= 1e-7, 'Aitken Leibniz bound' );
    ok( $out->{terms} < 10_000,               'Aitken Leibniz term bound' );
    is( Math::RiceMath::PlatesShells::series_sum_st( 5, 1e-9, sub { return 0; } ),
        { sum => 0, terms => 1 },
        'ST zero terms stop at once'
    );
}

# Given the remaining f64 Rust properties, when summed, then the same caveats and errors hold.
if (   Math::RiceMath::PlatesShells->can('series_sum_st')
    && Math::RiceMath::PlatesShells->can('series_sum_aitken') )
{
    my $harmonic = sub { my ($k) = @_; return 1 / ( $k + 1 ); };
    my $out      = Math::RiceMath::PlatesShells::series_sum_st( 1000, 1e-3, $harmonic );
    ok( $out->{sum} > 4 && $out->{terms} < 1000, 'ST is not a divergence test' );
    my $error = dies(
        sub {
            Math::RiceMath::PlatesShells::series_sum_st( 500, 1e-3, geometric(-2) );
        }
    );
    is( [ $error->kind_name, $error->field ],
        [ 'invalid_input',   'max_terms' ],
        'ST growing alternating series exhausts limit'
    );
    $error = dies(
        sub {
            Math::RiceMath::PlatesShells::series_sum_aitken( 1000, 1e-12, $harmonic );
        }
    );
    is( [ $error->kind_name, $error->field ],
        [ 'invalid_input',   'max_terms' ],
        'Aitken harmonic series exhausts limit'
    );
    is( Math::RiceMath::PlatesShells::series_sum_aitken( 5, 1e-9, sub { return 0; } ),
        { sum => 0, terms => 4 },
        'Aitken zero denominator uses partial sum'
    );
}
done_testing();
