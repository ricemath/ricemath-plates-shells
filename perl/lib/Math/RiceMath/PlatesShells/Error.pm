package Math::RiceMath::PlatesShells::Error;
use 5.020;
use strict;
use warnings;
use overload q{""} => 'message', fallback => 1;
my @classes = qw(Ok InvalidInput NullPointer Panic UnknownError);
my @kinds   = qw(ok invalid_input null_pointer panic unknown_error);

sub throw {
    my ( $class, %fields ) = @_;
    die bless \%fields, $class;
}

sub from_detail {
    my ( $class, $detail ) = @_;
    my $status = $detail->code;
    my $kind   = $status & 255;
    my %fields = (
        status    => $status,
        kind      => $kind,
        kind_name => $kinds[$kind] // 'unknown',
        field     => $detail->field,
        reason    => $detail->reason,
        position  => ( $status >> 8 ) - 1
    );
    for my $name (qw(field reason)) {
        $fields{$name} =~ s/\x00.*\z//xms;
    }
    my $bit = 1;
    for my $name (qw(expected found index expected_value found_value)) {
        $fields{$name} = $detail->$name() if $detail->set & $bit;
        $bit <<= 1;
    }
    return bless \%fields, $class . '::' . ( $classes[$kind] // 'UnknownError' );
}

sub message {
    my ($self) = @_;
    return $self->{message} // "$self->{kind_name}: $self->{field}: $self->{reason}";
}
for my $name (
    qw(status kind kind_name field reason position expected found index expected_value found_value))
{
    ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Install fixed accessor names only.
    no strict 'refs';
    *{$name} = sub { return $_[0]->{$name}; };
}

package Math::RiceMath::PlatesShells::Error::Ok;
use parent -norequire, 'Math::RiceMath::PlatesShells::Error';

package Math::RiceMath::PlatesShells::Error::InvalidInput;
use parent -norequire, 'Math::RiceMath::PlatesShells::Error';

package Math::RiceMath::PlatesShells::Error::NullPointer;
use parent -norequire, 'Math::RiceMath::PlatesShells::Error';

package Math::RiceMath::PlatesShells::Error::Panic;
use parent -norequire, 'Math::RiceMath::PlatesShells::Error';

package Math::RiceMath::PlatesShells::Error::UnknownError;
use parent -norequire, 'Math::RiceMath::PlatesShells::Error';

package Math::RiceMath::PlatesShells::Error::LibraryNotFound;
use parent -norequire, 'Math::RiceMath::PlatesShells::Error';
1;
__END__
=head1 NAME

Math::RiceMath::PlatesShells::Error - Structured C library failures

=head1 DESCRIPTION

Errors stringify to a message. Accessors are status, kind, kind_name, field,
reason, position, expected, found, index, expected_value and found_value.
Numeric details absent from the C presence mask return undef. Positions start
at zero; -1 means unknown. C kinds map to Ok, InvalidInput, NullPointer, Panic
and UnknownError subclasses. LibraryNotFound reports library search paths.
C<throw> raises an instance from named fields.

=cut
