package main;

use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use File::Spec ();
use FindBin    ();
use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
use Math::RiceMath::ChemProps ();

# Given the generated rows, when each named binding runs, then both precisions agree
# with the reference and invalid input raises an error.
plan( skip_all => 'repository reference files required' )
    if !-f File::Spec->catfile( $FindBin::Bin, File::Spec->updir, File::Spec->updir, 'tests',
    'data', 'inverse.tsv' );
my %seen;
for my $file (qw(inverse mixture)) {
    my $path = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, File::Spec->updir,
        'tests', 'data', "$file.tsv" );
    open my $fh, '<', $path or croak "open references: $!";
    my @lines = <$fh>;
    close $fh or croak "close references: $!";
    for my $line (@lines) {
        next if $line =~ /^\#/msx;
        chomp $line;
        my @row  = split /\t/msx, $line;
        my $name = $row[0];
        my @a    = split /[ ]+/msx, $row[1];
        my ( @args, @bad, $expected );
        if ( $file eq 'inverse' ) {
            my $n    = $name =~ /\A(?:wagner|dippr_10[25])/msx ? 4 : 5;
            my @coef = splice @a, 0, $n;
            @args     = ( \@coef, @a, @row[ 3 .. 5 ] );
            $expected = $row[2];
            @bad      = @args;
            $bad[-1]  = $bad[-2];
        }
        else {
            my @b = split /[ ]+/msx, $row[2];
            @args = $name =~ /\Akay_/msx ? ( \@a, \@b ) : ( @a, @b );
            push @args, $row[3] if $row[3] ne '-';
            $expected = $row[4];
            @bad      = @args;
            $bad[0]   = $name =~ /\Akay_/msx ? [] : -1;
        }
        for my $suffix ( q{}, '_f32' ) {
            my $call = Math::RiceMath::ChemProps->can( $name . $suffix );
            ok( defined $call, "export $name$suffix" );
            my $result = $call->(@args);
            my $eps    = $suffix                 ? 1.1920928955078125e-7 : 2.220446049250313e-16;
            my $scale  = abs($expected) > 1e-300 ? abs($expected)        : 1e-300;
            my $tolerance
                = $file eq 'inverse' ? ( $suffix ? 1e-5 : 1e-8 ) * $expected : 4 * $eps * $scale;
            ok( abs( $result - $expected ) <= $tolerance, "reference $name$suffix" );
            my $error = dies { $call->(@bad) };
            ok( defined $error, "invalid input $name$suffix" );
        }
        $seen{$name} = 1;
    }
}
is( scalar keys %seen, 14, 'all fourteen functions' );
done_testing;

1;
