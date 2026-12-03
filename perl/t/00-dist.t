use strict;
use warnings;
use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin ();

my $root = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

my %on_disk;
File::Find::find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $root );
            $rel =~ s{\\}{/}gmsx;
            $on_disk{$rel} = 1;
        },
    },
    $root,
);

open my $fh, '<', File::Spec->catfile( $root, 'MANIFEST' ) or die "MANIFEST: $!";
my %listed = map { s/\s+\z//msx; ( $_ => 1 ) } grep { /\S/msx } <$fh>;
close $fh or die "close: $!";

my @unlisted = grep { !$listed{$_} } sort keys %on_disk;
my @missing  = grep { !-e File::Spec->catfile( $root, $_ ) } sort keys %listed;
is( \@unlisted, [], 'every file of perl/ is in MANIFEST' );
is( \@missing,  [], 'every MANIFEST line exists' );

my $cargo = File::Spec->catfile( $root, File::Spec->updir, 'Cargo.toml' );
open my $cf, '<', $cargo or die "Cargo.toml: $!";
my ($version) = map { /^version\s*=\s*"([^"]+)"/msx ? $1 : () } <$cf>;
close $cf or die "close: $!";

use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
require Math::RiceMath::ChemProps;
is( $Math::RiceMath::ChemProps::VERSION, $version, '$VERSION equals Cargo.toml version' );
ok( Math::RiceMath::ChemProps->can('import'), 'the module loads' );

done_testing;
