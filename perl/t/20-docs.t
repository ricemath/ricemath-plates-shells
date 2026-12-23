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
plan( skip_all => 'repository checkout required' )
    if !-e File::Spec->catdir( $Bin, '..', '..', '.git' );
require Math::RiceMath::PlatesShells;

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

# Given the documented example, when run, then its source and output match the document.
my $root     = File::Spec->catdir( $Bin, '..', '..' );
my $script   = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my $doc      = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my ($source) = $doc =~ /^\#\# [ ]Quick [ ]start\n.*?```perl\n(.*?)^```/xms;
is( $source, read_text($script), 'Documented Perl block equals example.pl' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ( $before, $expected ) = $doc =~ /\A(.*?\Q$marker\E\s*```text\n)(.*?)^```/xms;
ok( defined $expected, 'Expected output marker and text block exist' );
open my $child, '-|', $EXECUTABLE_NAME, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script
    or croak "Cannot run example: $OS_ERROR";
my @actual  = <$child>;
my $success = close $child;
ok( $success, 'Example exits successfully' );

if ( defined $expected ) {
    my @expected = split /(?<=\n)/xms, $expected;
    is( scalar @actual, scalar @expected, 'Example output line count' );
    my $line = 1 + ( $before =~ tr/\n/\n/ );
    for my $index ( 0 .. $#expected ) {
        is( $actual[$index], $expected[$index], 'docs/perl.md line ' . ( $line + $index ) );
    }
}

# Given all optional exports, when the API table is read, then every name is documented.
my ($api) = $doc =~ /^\#\# [ ]Functions\n(.*?)^\#\# [ ]Errors/xms;
for my $name (@Math::RiceMath::PlatesShells::EXPORT_OK) {
    like( $api // q{}, qr/`\Q$name\E`/xms, "API documents $name" );
}

# Given each series entry, when its example runs, then its output and required details match.
my $double_reason = 'double because the C library has only double callbacks and no `_f32` exports';
like( $doc, qr/\Q$double_reason\E/xms, 'Series double-only ABI reason' );
for my $name (qw(series_sum_st series_sum_aitken)) {
    my ($entry) = $doc =~ /^\#\#\# [ ]`\Q$name\E`\n(.*?)(?=^\#|\z)/xms;
    ok( defined $entry, "$name entry exists" );
    next if !defined $entry;
    for my $part (qw(Inputs Units Result Errors)) {
        like( $entry, qr/\*\*\Q$part\E:/xms, "$name documents $part" );
    }
    my ( $code, $output ) = $entry =~ /```perl [ ]example\n(.*?)```.*?```text\n(.*?)```/xms;
    ok( defined $code && defined $output, "$name has example and output" );
    next if !defined $code || !defined $output;
    my $actual = q{};
    open my $capture, '>', \$actual or croak "Cannot capture output: $OS_ERROR";
    {
        local *STDOUT = $capture;
        my $example_ok = eval $code;    ## no critic (BuiltinFunctions::ProhibitStringyEval) -- Execute the documented Perl example to check its printed result.
        ok( $example_ok, "$name documented example runs" ) or diag($EVAL_ERROR);
    }
    close $capture or croak "Cannot close capture: $OS_ERROR";
    is( $actual, $output, "$name documented output" );
}

done_testing();
