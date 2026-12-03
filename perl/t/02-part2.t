package main;

use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use File::Spec ();
use FindBin    ();
use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
use Math::RiceMath::ChemProps ();

# The expected bits are not typed here. The gate writes the results of the Rust
# core for every fixture row (one run of the Rust example fixture_results) to the
# file named by RICEMATH_CHEM_PROPS_RESULTS; this test replays those rows through Perl.
my $results = $ENV{RICEMATH_CHEM_PROPS_RESULTS};
skip_all('RICEMATH_CHEM_PROPS_RESULTS is not set') if !$results;

# Rust function number => [ name, module, shape ]. Shape: s number, aN array of N,
# g counts and values of group_sum.
my @FUNCTIONS = (
    [ 'is_inchikey',        'compound',          'k' ],
    [ 'cg_tc',              'constantinou_gani', 's' ],
    [ 'cg_pc',              'constantinou_gani', 's' ],
    [ 'cg_vc',              'constantinou_gani', 's' ],
    [ 'cg_tb',              'constantinou_gani', 's' ],
    [ 'cg_tm',              'constantinou_gani', 's' ],
    [ 'cg_omega',           'constantinou_gani', 's' ],
    [ 'rackett_volume',     'density',           's s s s' ],
    [ 'rackett_volume_ref', 'density',           's s s s s' ],
    [ 'costald_volume',     'density',           's s s s' ],
    [ 'dippr_100',          'dippr',             'a5 s' ],
    [ 'dippr_101',          'dippr',             'a5 s' ],
    [ 'dippr_102',          'dippr',             'a4 s' ],
    [ 'dippr_104',          'dippr',             'a5 s' ],
    [ 'dippr_105',          'dippr',             'a4 s' ],
    [ 'dippr_106',          'dippr',             'a5 s s' ],
    [ 'dippr_107',          'dippr',             'a5 s' ],
    [ 'group_sum',          'groups',            'g' ],
    [ 'joback_tb',          'joback',            's' ],
    [ 'joback_tm',          'joback',            's' ],
    [ 'joback_tc',          'joback',            's s' ],
    [ 'joback_pc',          'joback',            's s' ],
    [ 'joback_vc',          'joback',            's' ],
    [ 'joback_hf',          'joback',            's' ],
    [ 'joback_gf',          'joback',            's' ],
    [ 'joback_hvap',        'joback',            's' ],
    [ 'joback_hfus',        'joback',            's' ],
    [ 'joback_cp',          'joback',            'a4 s' ],
    [ 'joback_viscosity',   'joback',            's a2 s' ],
);

sub to_number { my ($hex) = @_; return unpack 'd>', pack 'H16', $hex }
sub to_hex    { my ($num) = @_; return unpack 'H16', pack 'd>', $num }

sub build_args {
    my ( $shape, @flat ) = @_;
    my @args;
    for my $token ( split q{ }, $shape ) {
        if ( $token eq 'g' ) {
            my $count  = shift @flat;
            my @counts = splice @flat, 0, $count;
            push @args, \@counts, [@flat];
        }
        elsif ( $token =~ /\Aa(\d+)\z/msx ) { push @args, [ splice @flat, 0, $1 ] }
        else                                { push @args, shift @flat }
    }
    return @args;
}

open my $fh, '<', $results or croak "$results: $!";
my @rows;
while ( my $line = <$fh> ) {
    chomp $line;
    my ( $tag, $type, $number, $case, $args, $out, $status, $field ) = split /\t/msx, $line;
    next if $tag ne 'R' || $number >= @FUNCTIONS;
    push @rows,
        {
        type   => $type,
        number => $number,
        args   => [ map { to_number($_) } split /,/msx, $args ],
        out    => $out,
        status => $status,
        field  => $field eq q{-} ? q{} : $field,
        };
}
close $fh or croak "close: $!";

my %module_checked;
my %bits_checked;
for my $row (@rows) {
    my ( $name, $module, $shape ) = @{ $FUNCTIONS[ $row->{number} ] };
    my $perl_name = $row->{type} eq 'f32' ? "${name}_f32" : $name;
    my $code      = Math::RiceMath::ChemProps->can($perl_name);
    my @args      = build_args( $shape, @{ $row->{args} } );
    my $label     = "$perl_name case $row->{number}";
    if ( $row->{status} == 0 ) {
        next if ++$bits_checked{$perl_name} > 2;
        is( to_hex( $code->(@args) ), $row->{out}, "$label has the bits of the Rust core" );
    }
    else {
        next if $module_checked{ $row->{type} . $module }++;
        my $error = dies { $code->(@args) };
        my $kind  = $row->{status} & 255;
        my $class = $kind == 2 ? 'NoValue' : 'InvalidInput';
        isa_ok( $error, ["Math::RiceMath::ChemProps::Error::$class"], "$label error class" );
        is(
            $error,
            object {
                call status => $row->{status};
                call kind   => $kind;
                call field  => $row->{field};
                call position => int( $row->{status} / 256 ) - 1;
            },
            "$label error fields"
        );
    }
}
ok( scalar keys %bits_checked, 'some function rows were replayed' );
ok( scalar keys %module_checked, 'some error rows were replayed' );

my $key = ( 'A' x 14 ) . q{-} . ( 'B' x 10 ) . q{-} . 'N';
is( Math::RiceMath::ChemProps::is_inchikey($key),                 1, 'is_inchikey: a key' );
is( Math::RiceMath::ChemProps::is_inchikey_f32($key),             1, 'is_inchikey_f32: a key' );
is( Math::RiceMath::ChemProps::is_inchikey('invalid key'),        0, 'is_inchikey: not a key' );
is( Math::RiceMath::ChemProps::is_inchikey_f32('invalid key'),    0, 'is_inchikey_f32: not a key' );

my $missing = dies {
    Math::RiceMath::ChemProps::Error::LibraryNotFound->throw( reason => 'a path' );
};
isa_ok( $missing, ['Math::RiceMath::ChemProps::Error'], 'LibraryNotFound is an Error' );
like( "$missing", qr/a[ ]path/msx, 'an error stringifies to its message' );

# Every name of @EXPORT_OK has POD.
my $pm = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, 'lib', 'Math', 'RiceMath',
    'ChemProps.pm' );
open my $pf, '<', $pm or croak "$pm: $!";
my $pod = do { local $/ = undef; <$pf> };
close $pf or croak "close: $!";
my @no_pod = grep { $pod !~ /^=item[ ].*\b\Q$_\E\(/msx } @Math::RiceMath::ChemProps::EXPORT_OK;
is( \@no_pod, [], 'every name of @EXPORT_OK has POD' );
is( scalar @Math::RiceMath::ChemProps::EXPORT_OK, 58, '29 functions and 29 twins' );

done_testing;

1;
