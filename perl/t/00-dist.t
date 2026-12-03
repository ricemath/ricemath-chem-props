package main;

use strict;
use warnings;
use Test2::V0;
use Carp       qw(croak);
use File::Find ();
use File::Spec ();
use FindBin    ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gmsx;
            $on_disk{$rel} = 1;
        },
    },
    $root,
);

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or croak "MANIFEST: $!";
my @lines = <$fh>;
close $fh or croak "close: $!";
my %listed;
for my $line (@lines) {
    next if $line !~ /\S/msx;
    $line =~ s/\s+\z//msx;
    $listed{$line} = 1;
}

my @unlisted = grep { !$listed{$_} } sort keys %on_disk;
my @missing  = grep { !-e File::Spec->catfile( $root, $_ ) } sort keys %listed;
is( \@unlisted, [], 'every file of perl/ is in MANIFEST' );
is( \@missing,  [], 'every MANIFEST line exists' );

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cf, '<', $cargo or croak "Cargo.toml: $!";
my @cargo_lines = <$cf>;
close $cf or croak "close: $!";
my $version;
for my $line (@cargo_lines) {
    if ( $line =~ /^version\s*=\s*"([^"]+)"/msx ) {
        $version = $1;
        last;
    }
}

use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
require Math::RiceMath::ChemProps;
is( $Math::RiceMath::ChemProps::VERSION, $version, '$VERSION equals Cargo.toml version' );
ok( Math::RiceMath::ChemProps->can('import'), 'the module loads' );

done_testing;

1;
