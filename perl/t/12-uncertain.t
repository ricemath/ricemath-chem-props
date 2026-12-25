package main;

use strict;
use warnings;
use Test2::V0;
use File::Spec ();
use FindBin    ();
use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
use Math::RiceMath::ChemProps ();

# The C library is replaced by two stubs, so this test needs no shared library.
my ( @plain, @propagated );
my $note = 0;
{
    no warnings 'redefine';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- the stubs replace the FFI calls
    *Math::RiceMath::ChemProps::FFI::call      = sub { @plain = @_; return 42 };
    *Math::RiceMath::ChemProps::FFI::propagate = sub {
        @propagated = @_;
        return ( 1.5, 0.25, $note, [ 2, 3 ] );
    };
}

# Given plain numbers, when the function runs, then the plain path runs and returns a number.
is( Math::RiceMath::ChemProps::lorentz_sigma( 3, 4 ), 42, 'plain call returns the plain result' );
is( scalar @propagated,                               0,  'plain call does not propagate' );

# Given a record mixed with a plain number, when the function runs, then value, std_dev and gradient come back.
my $r = Math::RiceMath::ChemProps::lorentz_sigma( { value => 3, std_dev => 0.1 }, 4 );
is( $r,             { value => 1.5, std_dev => 0.25, gradient => [ 2, 3 ] }, 'record result' );
is( $propagated[2], undef,                                                   'no record argument' );
is( $propagated[3], [ 3, 4 ],   'values in the original order' );
is( $propagated[4], [ 0.1, 0 ], 'plain number is exact' );

# Given bad records, when the function runs, then the error names the reason.
for my $case (
    [ 'negative',  { value => 3, std_dev => -1 },                'std_dev' ],
    [ 'infinite',  { value => 3, std_dev => 9**9**9 },           'std_dev' ],
    [ 'nan',       { value => 3, std_dev => 9**9**9 / 9**9**9 }, 'std_dev' ],
    [ 'no value',  { std_dev => 1 },                             'sigma_i' ],
    [ 'extra key', { value => 3, sd => 1 },                      'sigma_i' ],
    )
{
    my ( $label, $arg, $field ) = @{$case};
    my $ok = eval { Math::RiceMath::ChemProps::lorentz_sigma( $arg, 4 ); 1 };
    my $e  = $@;
    ok( !$ok && ref $e && $e->isa('Math::RiceMath::ChemProps::Error::InvalidInput'),
        "$label rejected" );
    is( $e->field, $field, "$label field" );
}

my $fake = bless {}, 'Math::RiceMath::Uncertain';
my $ok   = eval { Math::RiceMath::ChemProps::lorentz_sigma( $fake, 4 ); 1 };
like( "$@", qr/correlation/msx, 'Uncertain object is refused for its lost correlations' );

# Given a near_limit note, when the function runs, then carp names the input.
$note = 1 + 256 * 2;
my @warn;
{
    local $SIG{__WARN__} = sub { push @warn, @_ };
    Math::RiceMath::ChemProps::lorentz_sigma( 3, { value => 4, std_dev => 1 } );
}
like( $warn[0], qr/near_limit:\ input\ sigma_j/msx, 'near_limit warning names the input' );

# Given an unavailable note, when the function runs, then it fails.
$note = 2 + 256;
my $usable
    = eval { Math::RiceMath::ChemProps::lorentz_sigma( { value => 3, std_dev => 1 }, 4 ); 1 };
ok( !$usable, 'no usable output raises an error' );
$note = 0;

# Given a record function, when a measured t is given, then the record leads and is passed through.
Math::RiceMath::ChemProps::record_eval( 'rec', { value => 300, std_dev => 1 } );
is( $propagated[2], 'rec', 'record passed first' );
is( $propagated[3], [300], 'record_eval value' );

done_testing;

1;
