package main;

use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use File::Spec ();
use FindBin    ();
use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
use Math::RiceMath::ChemProps ();

# Given generated reference rows, when each function runs, then it agrees and rejects a bad input.
for my $group (qw(inverse mixture)) {
    my $path = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, File::Spec->updir, 'tests',
        'data', "$group.tsv" );
    next if !-f $path;
    open my $fh, '<', $path or croak "$path: $!";
    my @lines = <$fh>;
    close $fh or croak "close $path: $!";
    for my $line (@lines) {
        next if $line =~ /\A\#/msx;
        chomp $line;
        my @f = split /\t/msx, $line;
        my ( $name, @args, $want, $tol );
        $name = $f[0];
        if ( $group eq 'inverse' ) {
            my @p = split /[ ]/msx, $f[1];
            my $n = $name =~ /\A(?:wagner|dippr_10[25])/msx ? 4 : 5;
            my @c = splice @p, 0, $n;
            @args = ( \@c, @p, @f[ 3 .. 5 ] );
            $want = $f[2];
            $tol  = 1e-8 * $want;
        }
        else {
            @args
                = $name =~ /\Akay/msx
                ? ( [ split /[ ]/msx, $f[1] ], [ split /[ ]/msx, $f[2] ] )
                : @f[ 1 .. 2 ];
            push @args, $f[3] if $f[3] ne '-';
            $want = $f[4];
            $tol  = 4 * 2**(-52) * ( abs($want) > 1e-300 ? abs($want) : 1e-300 );
        }
        my $function = Math::RiceMath::ChemProps->can($name);
        ok( defined $function, "export $name" );
        my $got = $function->(@args);
        ok( abs( $got - $want ) <= $tol, "$name reference" );
        if    ( $group eq 'inverse' ) { $args[-2] = 0; }
        elsif ( $name =~ /\Akay/msx ) { $args[0]  = []; }
        else                          { $args[0]  = -1; }
        my $error = dies { $function->(@args) };
        isa_ok( $error, ['Math::RiceMath::ChemProps::Error::InvalidInput'], "$name invalid input" );
    }
}

# Given each new page example, when evaluated by Perl, then it prints its documented output.
my $docpath
    = File::Spec->catfile( $FindBin::Bin, File::Spec->updir, File::Spec->updir, 'docs', 'perl.md' );
if ( -f $docpath ) {
    open my $docfh, '<', $docpath or croak "$docpath: $!";
    my $document = do { local $/ = undef; <$docfh> };
    close $docfh or croak "close $docpath: $!";
    while ( $document
        =~ /<!--[ ]expansion-example:[ ](\w+)[ ]-->\n\n```perl[ ]example\n(.*?)^```\n\nPrinted[ ]result:\n\n```text\n(.*?)^```/gmsx
        )
    {
        my ( $name, $code, $want ) = ( $1, $2, $3 );
        my $got = q{};
        open my $capture, '>', \$got or croak 'capture output';
        {
            local *STDOUT = $capture;
            eval $code;
            croak $@ if $@;
        }
        close $capture or croak 'close capture';
        is( $got, $want, "$name page output" );
    }
}
done_testing;
1;
