package Math::RiceMath::PlatesShells::FFI;
use 5.020;
use strict;
use warnings;
use Carp           qw(croak);
use English        qw(-no_match_vars);
use POSIX          qw(HUGE_VAL);
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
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
              $_ eq 'plate'                         ? "record($plate)*"
            : $_ eq 'edge'                          ? 'sint32'
            : $_ eq 'terms'                         ? 'uint32'
            : $_ eq 'patch'                         ? "$real\[4\]"
            : $_ =~ /\A(?:loads|size|at|load)\z/xms ? "$real\[2\]"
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
            = $shape eq '5'       ? qw(w slope mr mt shear)
            : $shape eq '4'       ? qw(w slope mx qx)
            : $shape eq 'Moments' ? qw(w mx my mxy)
            :                       qw(n_meridian n_hoop);
        return { map { $_ => $out->$_() } @fields };
    };
}

sub series_binding {
    my ($name)   = @_;
    my $ffi      = library();
    my $function = $ffi->function(
        'rm_platesshells_' . $name,
        [   '(uint32,opaque)->double', 'opaque', 'uint32', 'double',
            'double*', 'uint32*', "record(${prefix}::Detail)*"
        ],
        'sint32'
    );
    return sub {
        croak 'Wrong argument count' if @_ != 3;
        my ( $max_terms, $rel_tol, $term ) = @_;
        croak 'term must be a code reference' if ref $term ne 'CODE';
        local @DB::args = ();
        my ( $failure, $failed );

        # Keep this closure alive until the native call returns. A nonfinite term stops C.
        my $callback = $ffi->closure(
            sub {
                my ($index) = @_;
                my $value;
                {
                    local $EVAL_ERROR = q{};
                    my $ok = eval { $value = 0 + $term->($index); 1 };
                    if ( !$ok ) {
                        $failure = $EVAL_ERROR;
                        $failed  = 1;
                        return HUGE_VAL;
                    }
                }
                return $value;
            }
        );
        my ( $sum, $terms ) = ( 0, 0 );
        my $detail = Math::RiceMath::PlatesShells::FFI::Detail->new;
        my $status
            = $function->call( $callback, undef, $max_terms, $rel_tol, \$sum, \$terms, $detail );
        $callback = undef;
        ## no critic (ErrorHandling::RequireCarping) -- Preserve the original callback exception and its location.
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
