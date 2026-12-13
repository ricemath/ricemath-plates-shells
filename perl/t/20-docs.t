#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;

use Carp    qw(croak);
use English qw(-no_match_vars);
use File::Spec;
use File::Temp qw(tempfile);
use FindBin    qw($Bin);

require Test2::V0;
Test2::V0->import();
require Math::RiceMath::PlatesShells;

sub read_text {
    my ($path) = @_;
    open my $handle, '<', $path or croak "Cannot open $path: $OS_ERROR";
    local $INPUT_RECORD_SEPARATOR = undef;
    my $text = <$handle>;
    close $handle or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

# Given the page examples, when run through the binding, then their printed output matches.
my $root = File::Spec->catdir( $Bin, '..', '..' );
my $doc  = read_text( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my @examples;
my $code_block   = qr/```perl\n(.*?)^```\n/xms;
my $output_block = qr/(?:\s*<!--[^\n]+-->\n)?\s*```text\n(.*?)^```/xms;
while ( $doc =~ /$code_block$output_block/xmsg ) {
    push @examples, [ $1, $2 ];
}
is( scalar @examples, 21, 'Every function and both quick starts have runnable examples' );
for my $index ( 0 .. $#examples ) {
    my ( $source, $expected ) = @{ $examples[$index] };
    if ( $source !~ /\A(?:use[ ]|\#\!)/xms ) {
        $source = "use strict; use warnings; use Math::RiceMath::PlatesShells ();\n" . $source;
    }
    my ( $handle, $path ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$handle} $source or croak "Cannot write example: $OS_ERROR";
    close $handle           or croak "Cannot close example: $OS_ERROR";
    open my $child, '-|', $EXECUTABLE_NAME,
        '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $path
        or croak "Cannot run example: $OS_ERROR";
    my $actual  = do { local $INPUT_RECORD_SEPARATOR = undef; <$child> };
    my $success = close $child;
    ok( $success, "Example $index exits successfully" );
    is( $actual, $expected, "Example $index output matches the page" );
}

# Given the original checked example, when the page changes, then its source is preserved.
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
is( $examples[0][0], read_text($script), 'Quick start preserves example.pl' );

# Given optional exports, when the page is read, then every precision has a complete section.
for my $name (@Math::RiceMath::PlatesShells::EXPORT_OK) {
    ( my $base = $name ) =~ s/_f32\z//xms;
    my ($section) = $doc =~ /^\#\#\#[ ]`\Q$base\E`\n(.*?)(?=^\#\#|\z)/xms;
    ok( defined $section, "Section for $name" );
    like( $section // q{}, qr/\Q$name\E/xms, "Section names $name" );
    for my $part ( 'In plain words', qw(Call Inputs Result Errors Example Method) ) {
        like( $section // q{}, qr/\*\*\Q$part\E:\*\*/xms, "$name has $part" );
    }
}

# Given the page structure, when read in order, then installation precedes the function reference.
my $previous = -1;
for my $heading (
    'Install',      'Quick start', 'Functions',     'Errors',
    'Number types', 'Accuracy',    'Release notes', 'Help',
    'Technical notes'
    )
{
    my $position = index $doc, "\n## $heading\n";
    ok( $position > $previous, "$heading exists in order" );
    $previous = $position;
}

done_testing();
