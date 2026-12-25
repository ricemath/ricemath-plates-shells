package Math::RiceMath::PlatesShells::FFI;
use 5.020;
use strict;
use warnings;
use Carp                  qw(carp croak);
use Scalar::Util          qw(blessed);
use FFI::Platypus::Buffer qw(scalar_to_pointer);
use English               qw(-no_match_vars);
use POSIX                 qw(HUGE_VAL);
use Scalar::Util          qw(looks_like_number);
use Cwd                   qw(abs_path);
use File::Basename        qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::PlatesShells;
use Math::RiceMath::PlatesShells::Error;
my $prefix = __PACKAGE__;

sub library {
    my $path = Math::RiceMath::PlatesShells::find_library();
    my $new  = FFI::Platypus->new( api => 2 );
    $new->lib($path);
    return $new;
}

sub binding {
    my ( $name, $names, $shape, $single ) = @_;
    my $real   = $single ? 'float' : 'double';
    my $plate  = $prefix . ( $single ? '::Plate32' : '::Plate64' );
    my $result = $prefix . '::Result' . $shape . ( $single ? 'f32' : 'f64' );
    my @types  = map {
              $_ eq 'plate'                                   ? "record($plate)*"
            : $_ eq 'edges'                                   ? 'sint32[2]'
            : $_ eq 'edge'                                    ? 'sint32'
            : $_ eq 'terms'                                   ? 'uint32'
            : $_ eq 'patch'                                   ? "$real\[4\]"
            : $_ =~ /\A(?:loads|size|at|load|pressures)\z/xms ? "$real\[2\]"
            : $real
    } @{$names};
    my $function = library()
        ->function( $name, [ @types, "record($result)*", "record(${prefix}::Detail)*" ], 'sint32' );
    return sub {
        my @args = @_;
        croak 'Wrong argument count' if @args != @{$names};
        if ( $names->[0] eq 'plate' ) {
            $args[0] = $plate->new( $args[0] );
        }
        my $out    = $result->new;
        my $detail = Math::RiceMath::PlatesShells::FFI::Detail->new;
        my $status = $function->call( @args, $out, $detail );
        croak( Math::RiceMath::PlatesShells::Error->from_detail($detail) ) if $status;
        my @fields
            = $shape eq '5'         ? qw(w slope mr mt shear)
            : $shape eq '4'         ? qw(w slope mx qx)
            : $shape eq 'Moments'   ? qw(w mx my mxy)
            : $shape eq 'Offcentre' ? qw(w mr mt mrt)
            :                         qw(n_meridian n_hoop);
        return { map { $_ => $out->$_() } @fields };
    };
}

# True when an argument is an Uncertain object or holds a record with a value and std_dev.
sub needs_uncertain {
    my @args = @_;
    for my $arg (@args) {
        next     if !ref $arg;
        return 1 if blessed $arg;
        next     if ref $arg ne 'HASH';
        return 1 if exists $arg->{value} || exists $arg->{std_dev};
        return 1 if grep { ref $_ } values %{$arg};
    }
    return 0;
}

my %outputs = ( 5 => [qw(w slope mr mt shear)], 2 => [qw(n_meridian n_hoop)] );

# Split the arguments into values, standard deviations, input names and the edge choice.
sub collect_inputs {
    my ( $names, @args ) = @_;
    my ( @values, @stds, @inputs );
    my $edge = 0;
    for my $i ( 0 .. $#args ) {
        my ( $input, $arg ) = ( $names->[$i], $args[$i] );
        my @real = $input eq 'plate' ? qw(e h nu) : ($input);
        if ( $input eq 'edge' ) {
            croak 'edge is a discrete choice: pass a plain number' if ref $arg;
            $edge = $arg;
            next;
        }
        if ( $input eq 'plate' ) {
            croak 'plate: pass e, h and nu in a hash { e => ..., h => ..., nu => ... }'
                if ref $arg ne 'HASH';
        }
        for my $k (@real) {
            my $one = $input eq 'plate' ? $arg->{$k} : $arg;
            if ( blessed $one ) {
                croak
                    "$k: an Uncertain object would lose its correlations; pass { value => ..., std_dev => ... } and use the gradient";
            }
            if ( ref $one eq 'HASH' ) {
                croak "$k: an uncertain input needs the keys value and std_dev"
                    if !defined $one->{value} || !defined $one->{std_dev};
                push @values, 0 + $one->{value};
                push @stds,   0 + $one->{std_dev};
            }
            else {
                push @values, 0 + $one;
                push @stds,   0;
            }
            push @inputs, $k;
        }
    }
    return ( \@values, \@stds, \@inputs, $edge );
}

# Measured inputs: a plain number or { value => ..., std_dev => ... }; the inputs are independent.
sub uncertain_call {
    my ( $name, $names, $shape, @args ) = @_;
    croak 'This function has no uncertain form'
        if $shape !~ /\A[25]\z/xms || $name =~ /edges|ring/xms;
    croak 'Wrong argument count' if @args != @{$names};
    my ( $values, $stds, $inputs, $edge ) = collect_inputs( $names, @args );
    my ( @values, @stds, @inputs ) = ();
    @values = @{$values};
    @stds   = @{$stds};
    @inputs = @{$inputs};
    my ( $n, $m ) = ( scalar @inputs, $shape );
    my $plate    = $names->[0] eq 'plate';
    my $ffi      = library();
    my @types    = ( $plate ? 'sint32' : () );
    my $function = $ffi->function( "${name}_propagate",
        [ @types, ('opaque') x 7, "record(${prefix}::Detail)*" ], 'sint32' );
    my $note_text = $ffi->function( 'rm_platesshells_note_text' => ['sint32'] => 'string' );
    my ( $vb, $sb ) = ( pack( 'd*', @values ), pack( 'd*', @stds ) );
    my ( $ov, $os, $on, $og )
        = ( "\0" x ( 8 * $m ), "\0" x ( 8 * $m ), "\0" x ( 4 * $m ), "\0" x ( 8 * $m * $n ) );
    my $detail = Math::RiceMath::PlatesShells::FFI::Detail->new;
    my $status = $function->call(
        ( $plate ? $edge : () ), scalar_to_pointer($vb),
        scalar_to_pointer($sb),  undef,
        scalar_to_pointer($ov),  scalar_to_pointer($os),
        scalar_to_pointer($on),  scalar_to_pointer($og),
        $detail
    );
    croak( Math::RiceMath::PlatesShells::Error->from_detail($detail) ) if $status;
    my @v    = unpack 'd*', $ov;
    my @s    = unpack 'd*', $os;
    my @note = unpack 'l*', $on;
    my @g    = unpack 'd*', $og;
    my ( %result, %unavailable, @warnings );

    for my $i ( 0 .. $m - 1 ) {
        my $field = $outputs{$shape}[$i];
        my $kind  = $note[$i] & 255;
        my $input = $inputs[ ( $note[$i] >> 8 ) - 1 ] // q{};
        if ( $kind == 2 ) {
            $result{$field} = undef;
            $unavailable{$field}
                = $note_text->( $note[$i] ) . ( $input ne q{} ? " ($input)" : q{} );
            next;
        }
        my %gradient;
        @gradient{@inputs} = @g[ $i * $n .. $i * $n + $n - 1 ];
        $result{$field}    = { value => $v[$i], std_dev => $s[$i], gradient => \%gradient };
        push @warnings, "near_limit: $input"
            if $kind == 1 && !grep { $_ eq "near_limit: $input" } @warnings;
    }
    carp $_ for @warnings;
    return { %result, warnings => \@warnings, unavailable => \%unavailable };
}

sub series_binding {
    my ($name)   = @_;
    my $ffi      = library();
    my $function = $ffi->function(
        $name,
        [   '(uint32,opaque)->double', 'opaque', 'uint32', 'double',
            'double*', 'uint32*', "record(${prefix}::Detail)*"
        ],
        'sint32'
    );
    return sub {
        croak 'Wrong argument count' if @_ != 3;
        my ( $max_terms, $rel_tol, $term ) = @_;
        croak 'term must be a code reference' if ref $term ne 'CODE';

        # Reject values that uint32 conversion would wrap or truncate.
        if (  !defined $max_terms
            || ref $max_terms
            || !looks_like_number($max_terms)
            || !( $max_terms >= 0 && $max_terms <= 4294967295 )
            || $max_terms != int $max_terms )
        {
            Math::RiceMath::PlatesShells::Error::InvalidInput->throw(
                status    => 1,
                kind      => 1,
                kind_name => 'invalid_input',
                field     => 'max_terms',
                position  => -1,
                reason    => 'must be an integer from 0 to 4294967295'
            );
        }
        my ( $failure, $failed );

        # This lexical closure remains alive until the synchronous C call returns.
        my $callback = $ffi->closure(
            sub {
                my ($k) = @_;
                my $value;
                my $success = eval { $value = 0 + $term->($k); 1 };
                if ( !$success ) {
                    $failure = $EVAL_ERROR;
                    $failed  = 1;
                    return HUGE_VAL() - HUGE_VAL();
                }
                return $value;
            }
        );
        my ( $sum, $terms ) = ( 0, 0 );
        my $detail = Math::RiceMath::PlatesShells::FFI::Detail->new;
        my $status
            = $function->call( $callback, undef, $max_terms, $rel_tol, \$sum, \$terms, $detail );
        ## no critic (ErrorHandling::RequireCarping) -- Rethrow the exact callback exception after the native call.
        die $failure                                                       if $failed;
        croak( Math::RiceMath::PlatesShells::Error->from_detail($detail) ) if $status;
        return { sum => $sum, terms => $terms };
    };
}

## no critic (Modules::ProhibitMultiplePackages) -- ABI record layouts need distinct classes in this internal file.
package Math::RiceMath::PlatesShells::FFI::Plate64;
use FFI::Platypus::Record;
record_layout_1(qw(double e double h double nu));

package Math::RiceMath::PlatesShells::FFI::Plate32;
use FFI::Platypus::Record;
record_layout_1(qw(float e float h float nu));

package Math::RiceMath::PlatesShells::FFI::Result5f64;
use FFI::Platypus::Record;
record_layout_1(qw(double w double slope double mr double mt double shear));

package Math::RiceMath::PlatesShells::FFI::Result5f32;
use FFI::Platypus::Record;
record_layout_1(qw(float w float slope float mr float mt float shear));

package Math::RiceMath::PlatesShells::FFI::Result4f64;
use FFI::Platypus::Record;
record_layout_1(qw(double w double slope double mx double qx));

package Math::RiceMath::PlatesShells::FFI::Result4f32;
use FFI::Platypus::Record;
record_layout_1(qw(float w float slope float mx float qx));

package Math::RiceMath::PlatesShells::FFI::ResultMomentsf64;
use FFI::Platypus::Record;
record_layout_1(qw(double w double mx double my double mxy));

package Math::RiceMath::PlatesShells::FFI::ResultMomentsf32;
use FFI::Platypus::Record;
record_layout_1(qw(float w float mx float my float mxy));

package Math::RiceMath::PlatesShells::FFI::ResultOffcentref64;
use FFI::Platypus::Record;
record_layout_1(qw(double w double mr double mt double mrt));

package Math::RiceMath::PlatesShells::FFI::ResultOffcentref32;
use FFI::Platypus::Record;
record_layout_1(qw(float w float mr float mt float mrt));

package Math::RiceMath::PlatesShells::FFI::Result2f64;
use FFI::Platypus::Record;
record_layout_1(qw(double n_meridian double n_hoop));

package Math::RiceMath::PlatesShells::FFI::Result2f32;
use FFI::Platypus::Record;
record_layout_1(qw(float n_meridian float n_hoop));

package Math::RiceMath::PlatesShells::FFI::Detail;
use FFI::Platypus::Record;
record_layout_1(
    qw(sint32 code uint32 set uint64 expected uint64 found uint64 index
        double expected_value double found_value string(32) field string(128) reason)
);
1;
__END__
=head1 NAME

Math::RiceMath::PlatesShells::FFI - Internal native library records and loader

=head1 DESCRIPTION

RICEMATH_PLATES_SHELLS_LIB selects the library; the default is target/release
under the repository root (.so, or .dylib on macOS). Missing paths throw LibraryNotFound.

=cut
