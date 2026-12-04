package Math::RiceMath::PlatesShells;

use 5.020;
use strict;
use warnings;

use Exporter qw(import);

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::PlatesShells - Thin plate and shell mechanics through the C library

=head1 SYNOPSIS

    use Math::RiceMath::PlatesShells ();

=head1 DESCRIPTION

This distribution provides the Perl binding scaffold for the RiceMath plates
and shells C library. Numeric functions will use FFI::Platypus 2.x. No functions
are exported by this initial distribution scaffold.

=head1 LICENSE

Copyright (c) Kevin J. Rice.

Licensed under MIT OR Apache-2.0.

=cut
