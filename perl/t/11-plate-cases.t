#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use File::Spec;
use FindBin qw($Bin);
require Test2::V0;
Test2::V0->import();
require Math::RiceMath::PlatesShells;

my $root = File::Spec->catdir( $Bin, '..', '..' );
plan( skip_all => 'repository reference tables required' )
    if !-d File::Spec->catdir( $root, 'tests', 'data' );
my %edge = ( ss => 0, clamped => 1, guided => 2, free => 3 );

sub invoke {
    my ( $name, @args ) = @_;
    my $call = Math::RiceMath::PlatesShells->can($name);
    croak "Missing function $name" if !defined $call;
    return $call->(@args);
    return;
}

# Given independent rows, when Perl calls each load, then Rust's reference bound holds.
sub replay_table {
    my ($table) = @_;
    my $path = File::Spec->catfile( $root, 'tests', 'data', "$table.tsv" );
    open my $handle, '<', $path or croak "Cannot open $path: $OS_ERROR";
    my ( $count, $bad ) = ( 0, 0 );
    my @lines = <$handle>;
    close $handle or croak "Cannot close $path: $OS_ERROR";
    for my $line (@lines) {
        next if $line =~ /\A(?:[#]|function)/xms;
        chomp $line;
        my @f     = split /\t/xms, $line;
        my @a     = split /,/xms,  $f[3];
        my $plate = { e => $a[0], h => $a[1], nu => $a[2] };
        my ( $name, @args, $index, $expected, $bound, @fields );
        if ( $table =~ /\Aannular/xms ) {
            my @edges = map { $edge{$_} } split /,/xms, $f[1];
            @args = ( $plate, \@edges, @a[ 3 .. 5 ] );
            push @args, $a[6] if $f[0] eq 'annular_ring';
            push @args, $a[7];
            my $single = $table =~ /f32\z/xms;
            $name = $f[0] . ( $single ? '_f32' : q{} );
            ( $index, $expected ) = @f[ 4, 6 ];
            $bound  = $f[8] * ( $single ? 2**-23 : 2**-52 ) * $f[7];
            @fields = qw(w slope mr mt shear);
        }
        else {
            my @edges = map { $_ eq 'free' ? 2 : $edge{$_} } @f[ 1, 2 ];
            my $q     = $f[0] eq 'hydrostatic' ? [ @a[ 5, 6 ] ] : $a[5];
            @args = ( $plate, \@edges, [ @a[ 3, 4 ] ], $q );
            push @args, [ @a[ 6, 7 ] ] if $f[0] eq 'point';
            push @args, [ @f[ 4, 5 ] ], $f[6];
            $name = 'levy_edges_' . $f[0];
            ( $index, $expected ) = @f[ 7, 8 ];
            $bound  = 1e-10 * $f[9];
            @fields = qw(w mx my mxy);
        }
        my $got = invoke( $name, @args )->{ $fields[$index] };
        if ( !( abs( $got - $expected ) <= $bound ) ) {
            note("$table row $count: $got, expected $expected") if !$bad;
            $bad++;
        }
        $count++;
    }
    ok( $count > 100, "$table contains reference rows" );
    is( $bad, 0, "$table satisfies every reference bound" );
    return;
}

# Given each load and precision, when an input is invalid, then Perl raises InvalidInput.
my $plate   = { e => 12, h => 1, nu => 0.3 };
my @invalid = (
    [ annular_uniform_edges  => [ $plate, [ 1, 3 ], -1, 0.2, 1, 0.5 ] ],
    [ annular_ring           => [ $plate, [ 1, 3 ], 1, 0.2, 1, 2, 0.5 ] ],
    [ levy_edges_uniform     => [ $plate, [ 1, 2 ], [ 2, 3 ], 1, [ 1, 0 ], 0 ] ],
    [ levy_edges_hydrostatic => [ $plate, [ 1, 2 ], [ 2, 3 ], [ 1, 2 ], [ 1, 0 ], 0 ] ],
    [ levy_edges_point       => [ $plate, [ 1, 2 ], [ 2, 3 ], 1, [ 3, 0 ], [ 1, 0 ], 1 ] ],
);

sub invalid_inputs {
    for my $suffix ( q{}, '_f32' ) {
        for my $row (@invalid) {
            my $error = dies( sub { invoke( $row->[0] . $suffix, @{ $row->[1] } ); } );
            isa_ok( $error, ['Math::RiceMath::PlatesShells::Error::InvalidInput'] );
        }
    }

    return;
}

# Given the page examples, when the five calls run, then their printed deflections match.
sub page_examples {
    my @examples = (
        [ annular_uniform_edges  => [ $plate, [ 1, 3 ], 1, .2, 1, .5 ] ],
        [ annular_ring           => [ $plate, [ 1, 3 ], 1, .2, 1, .6, .5 ] ],
        [ levy_edges_uniform     => [ $plate, [ 1, 2 ], [ 2, 3 ], 1, [ 1, 0 ], 21 ] ],
        [ levy_edges_hydrostatic => [ $plate, [ 1, 2 ], [ 2, 3 ], [ 1, 2 ], [ 1, 0 ], 21 ] ],
        [ levy_edges_point       => [ $plate, [ 1, 2 ], [ 2, 3 ], 1, [ 1, .3 ], [ 1, 0 ], 21 ] ],
    );
    my $page = File::Spec->catfile( $root, 'docs', 'perl.md' );
    open my $doc, '<', $page or croak "Cannot open $page: $OS_ERROR";
    my @text = <$doc>;
    close $doc or croak "Cannot close $page: $OS_ERROR";
    my $text = join q{}, @text;
    for my $row (@examples) {
        my $name = $row->[0];
        my ($expected) = $text =~ /Example:[ ]`\Q$name\E\([^\n]*?prints[ ]`([^`]+)`/xms;
        ok( defined $expected, "$name has a page example" );
        my $got = invoke( $name, @{ $row->[1] } );
        is( sprintf( '%.10f', $got->{w} ), $expected, "$name page output" );
    }

    return;
}

replay_table($_) for qw(annular_edges annular_edges_f32 levy_edges);
invalid_inputs();
page_examples();

done_testing();
