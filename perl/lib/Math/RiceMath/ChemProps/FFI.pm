package Math::RiceMath::ChemProps::FFI;

use strict;
use warnings;

use Carp           qw(croak);
use Encode         ();
use File::Basename qw(dirname);
use File::Spec     ();
use FFI::Platypus 2.00;
use Math::RiceMath::ChemProps::Error ();

our $VERSION = '0.1.0';

my $DETAIL = 'record(Math::RiceMath::ChemProps::FFI::Detail)*';
my $FFI;
my %FUNCTION;

# The path of the C library: the environment first, then the build directory.
sub library_path {
    my $env  = $ENV{RICEMATH_CHEM_PROPS_LIB};
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my @up   = ( File::Spec->updir ) x 5;
    my $root = File::Spec->catdir( dirname( File::Spec->rel2abs(__FILE__) ), @up );
    my $file = File::Spec->catfile( $root, 'target', 'release',
        "libricemath_chem_props_capi.$ext" );
    return $env if defined $env && -f $env;
    return $file if -f $file;
    my $named = $env // 'RICEMATH_CHEM_PROPS_LIB (unset)';
    Math::RiceMath::ChemProps::Error::LibraryNotFound->throw(
        kind_name => 'library_not_found',
        reason    => "not found: $named, $file",
    );
}

sub _ffi {
    $FFI //= FFI::Platypus->new( api => 2, lib => [ library_path() ] );
    return $FFI;
}

sub kind_name {
    my ($code) = @_;
    my $fn = _ffi()->function( rm_chemprops_error_kind_name => ['sint32'] => 'string' );
    return $fn->call($code);
}

# The Platypus argument types of a list of argument names (see ChemProps.pm).
sub _types {
    my ( $real, $specs ) = @_;
    my @types;
    for my $spec ( @{$specs} ) {
        if ( $spec =~ /[\$]\z/msx )     { push @types, 'string', 'size_t' }
        elsif ( $spec =~ /[*]\z/msx )   { push @types, $real . '[]', 'size_t' }
        elsif ( $spec =~ /:(\d+)\z/msx ) { push @types, $real . "[$1]" }
        else                            { push @types, $real }
    }
    return @types;
}

sub _function {
    my ( $name, $real, $specs ) = @_;
    my $has_key = grep { /[\$]\z/msx } @{$specs};
    my $out     = $has_key ? 'sint32' : $real;
    my @types   = ( _types( $real, $specs ), "$out*", $DETAIL );
    $FUNCTION{$name} //= _ffi()->function( $name => \@types => 'sint32' );
    return $FUNCTION{$name};
}

# The flat C arguments of the Perl arguments.
sub _flatten {
    my ( $name, $specs, $args ) = @_;
    croak "$name: expected " . scalar @{$specs} . ' arguments' if @{$specs} != @{$args};
    my @flat;
    for my $i ( 0 .. $#{$specs} ) {
        my ( $spec, $arg ) = ( $specs->[$i], $args->[$i] );
        if ( $spec =~ /[\$]\z/msx ) {
            my $bytes = Encode::encode( 'UTF-8', $arg );
            push @flat, $bytes, length $bytes;
        }
        elsif ( $spec =~ /[*]\z/msx ) { push @flat, $arg, scalar @{$arg} }
        else {
            if ( $spec =~ /:(\d+)\z/msx && @{$arg} != $1 ) {
                croak "$name: $spec needs $1 elements";
            }
            push @flat, $arg;
        }
    }
    return @flat;
}

# Calls the C function; returns the output, or throws the error of the code.
sub call {
    my ( $name, $real, $specs, @args ) = @_;
    my $function = _function( $name, $real, $specs );
    my @flat     = _flatten( $name, $specs, \@args );
    my $detail   = Math::RiceMath::ChemProps::FFI::Detail->new;
    my $out      = 0;
    my $code     = $function->call( @flat, \$out, $detail );
    if ( $code != 0 ) {
        my $name_of_kind = kind_name($code);
        croak Math::RiceMath::ChemProps::Error->from_detail( $code, $detail, $name_of_kind );
    }
    return $out;
}

## no critic (Modules::ProhibitMultiplePackages) -- the C record is a small class of this file
package Math::RiceMath::ChemProps::FFI::Detail;

use FFI::Platypus::Record;

record_layout_1(
    int32        => 'code',
    uint32       => 'set',
    uint64       => 'expected',
    uint64       => 'found',
    uint64       => 'index',
    double       => 'expected_value',
    double       => 'found_value',
    'string(32)' => 'field',
    'string(128)' => 'reason',
);

1;

__END__

=head1 NAME

Math::RiceMath::ChemProps::FFI - internal FFI::Platypus plumbing of ChemProps

=head1 DESCRIPTION

Internal. Finds the C library (C<RICEMATH_CHEM_PROPS_LIB>, else
C<target/release/libricemath_chem_props_capi.so> under the repository root, with
C<.dylib> on macOS), declares the C records and calls the C functions. When the
library is missing it throws C<Math::RiceMath::ChemProps::Error::LibraryNotFound>.

=head1 FUNCTIONS

=over 4

=item library_path

The path of the C library.

=item kind_name

The name of the kind of a status code, from the C library.

=item call

Calls one C function and throws the error class of a non-zero status.

=back

=cut
