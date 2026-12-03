package Math::RiceMath::ChemProps;

use strict;
use warnings;

use Exporter 'import';
use Math::RiceMath::ChemProps::Error ();
use Math::RiceMath::ChemProps::FFI   ();
use Symbol qw(qualify_to_ref);

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# One line per function: the name (the C function is rm_chemprops_<name>, and
# rm_chemprops_<name>_f32 for the twin) and its argument names. A name ending in
# ":N" is an array of N numbers, in "*" a list of numbers (C pointer and length),
# in "$" a text (C pointer and length).
my @TABLE = (
    [ 'is_inchikey',        'key$' ],
    [ 'cg_tc',              'sum' ],
    [ 'cg_pc',              'sum' ],
    [ 'cg_vc',              'sum' ],
    [ 'cg_tb',              'sum' ],
    [ 'cg_tm',              'sum' ],
    [ 'cg_omega',           'sum' ],
    [ 'rackett_volume',     qw(tc pc zra t) ],
    [ 'rackett_volume_ref', qw(tc zra t_ref v_ref t) ],
    [ 'costald_volume',     qw(tc v_star omega t) ],
    [ 'dippr_100',          qw(c:5 t) ],
    [ 'dippr_101',          qw(c:5 t) ],
    [ 'dippr_102',          qw(c:4 t) ],
    [ 'dippr_104',          qw(c:5 t) ],
    [ 'dippr_105',          qw(c:4 t) ],
    [ 'dippr_106',          qw(c:5 tc t) ],
    [ 'dippr_107',          qw(c:5 t) ],
    [ 'group_sum',          qw(counts* values*) ],
    [ 'joback_tb',          'sum' ],
    [ 'joback_tm',          'sum' ],
    [ 'joback_tc',          qw(tb sum) ],
    [ 'joback_pc',          qw(atoms sum) ],
    [ 'joback_vc',          'sum' ],
    [ 'joback_hf',          'sum' ],
    [ 'joback_gf',          'sum' ],
    [ 'joback_hvap',        'sum' ],
    [ 'joback_hfus',        'sum' ],
    [ 'joback_cp',          qw(sums:4 t) ],
    [ 'joback_viscosity',   qw(mw sums:2 t) ],
);

for my $row (@TABLE) {
    my ( $name, @specs ) = @{$row};
    for my $twin ( [ $name, 'double' ], [ $name . '_f32', 'float' ] ) {
        my ( $perl_name, $real ) = @{$twin};
        my $c_name = 'rm_chemprops_' . $perl_name;
        my $glob   = qualify_to_ref( $perl_name, __PACKAGE__ );
        *{$glob} = sub {
            return Math::RiceMath::ChemProps::FFI::call( $c_name, $real, \@specs, @_ );
        };
        push @EXPORT_OK, $perl_name;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::ChemProps - Perl binding of the ricemath chemical property library

=head1 SYNOPSIS

    use Math::RiceMath::ChemProps qw(cg_tc dippr_100);
    my $tc = cg_tc(2.5);
    my $cp = dippr_100( [ 1, 2, 3, 4, 5 ], 300 );

=head1 DESCRIPTION

This module binds the C library of the ricemath chemical property crate
with L<FFI::Platypus>. Each function has the arguments of the Rust function of the
same name. A function with the suffix C<_f32> calls the C entry for C<float>. All
coefficients are inputs of the caller. An array argument is an array reference.
Units: K, Pa, m3/mol, g/mol.

The C library is found with the environment variable C<RICEMATH_CHEM_PROPS_LIB>
(a path), else in C<target/release> under the repository root.

=head1 FUNCTIONS

Each function below has a twin with the suffix C<_f32>.

=head2 compound

=over 4

=item is_inchikey( $key ), is_inchikey_f32( $key )

Returns 1 when the text has the form of a standard InChIKey, else 0.

=back

=head2 constantinou_gani

=over 4

=item cg_tc( $sum ), cg_tc_f32( $sum )

=item cg_pc( $sum ), cg_pc_f32( $sum )

=item cg_vc( $sum ), cg_vc_f32( $sum )

=item cg_tb( $sum ), cg_tb_f32( $sum )

=item cg_tm( $sum ), cg_tm_f32( $sum )

=item cg_omega( $sum ), cg_omega_f32( $sum )

=back

=head2 density

=over 4

=item rackett_volume( $tc, $pc, $zra, $t ), rackett_volume_f32( $tc, $pc, $zra, $t )

=item rackett_volume_ref( $tc, $zra, $t_ref, $v_ref, $t ), rackett_volume_ref_f32( $tc, $zra, $t_ref, $v_ref, $t )

=item costald_volume( $tc, $v_star, $omega, $t ), costald_volume_f32( $tc, $v_star, $omega, $t )

=back

=head2 dippr

The array C<$c> has 5 numbers, and 4 for C<dippr_102> and C<dippr_105>.

=over 4

=item dippr_100( $c, $t ), dippr_100_f32( $c, $t )

=item dippr_101( $c, $t ), dippr_101_f32( $c, $t )

=item dippr_102( $c, $t ), dippr_102_f32( $c, $t )

=item dippr_104( $c, $t ), dippr_104_f32( $c, $t )

=item dippr_105( $c, $t ), dippr_105_f32( $c, $t )

=item dippr_106( $c, $tc, $t ), dippr_106_f32( $c, $tc, $t )

=item dippr_107( $c, $t ), dippr_107_f32( $c, $t )

=back

=head2 groups

=over 4

=item group_sum( $counts, $values ), group_sum_f32( $counts, $values )

=back

=head2 joback

=over 4

=item joback_tb( $sum ), joback_tb_f32( $sum )

=item joback_tm( $sum ), joback_tm_f32( $sum )

=item joback_tc( $tb, $sum ), joback_tc_f32( $tb, $sum )

=item joback_pc( $atoms, $sum ), joback_pc_f32( $atoms, $sum )

=item joback_vc( $sum ), joback_vc_f32( $sum )

=item joback_hf( $sum ), joback_hf_f32( $sum )

=item joback_gf( $sum ), joback_gf_f32( $sum )

=item joback_hvap( $sum ), joback_hvap_f32( $sum )

=item joback_hfus( $sum ), joback_hfus_f32( $sum )

=item joback_cp( $sums, $t ), joback_cp_f32( $sums, $t )

The array C<$sums> has 4 numbers.

=item joback_viscosity( $mw, $sums, $t ), joback_viscosity_f32( $mw, $sums, $t )

The array C<$sums> has 2 numbers.

=back

=head1 ERRORS

A call with a non-zero C status throws an object of a subclass of
L<Math::RiceMath::ChemProps::Error> (C<InvalidInput>, C<NoValue>, C<NullPointer>,
C<Panic> or C<UnknownError>) with the fields of the C error detail. A missing C
library throws C<Math::RiceMath::ChemProps::Error::LibraryNotFound>. A wrong count
of arguments or array elements dies with a plain message.

=head1 LICENSE

MIT OR Apache-2.0

=cut
