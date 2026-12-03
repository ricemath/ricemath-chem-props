package Math::RiceMath::ChemProps;

use strict;
use warnings;

use Exporter 'import';
use Math::RiceMath::ChemProps::Error ();
use Math::RiceMath::ChemProps::FFI   ();
use Symbol qw(qualify_to_ref);

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();
our %SPEC;

# One line per group of functions: the names (the C function is rm_chemprops_<name>,
# and rm_chemprops_<name>_f32 for the twin) and the argument names. "name:N" is an
# array of N numbers, "name*" a list of numbers, "name$" a text.
my @TABLE = (
    [ 'is_inchikey',                                                            'key$' ],
    [ 'cg_tc cg_pc cg_vc cg_tb cg_tm cg_omega',                                 'sum' ],
    [ 'rackett_volume',                                                         'tc pc zra t' ],
    [ 'rackett_volume_ref',                                                     'tc zra t_ref v_ref t' ],
    [ 'costald_volume',                                                         'tc v_star omega t' ],
    [ 'dippr_100 dippr_101 dippr_104 dippr_107',                                'c:5 t' ],
    [ 'dippr_102 dippr_105',                                                    'c:4 t' ],
    [ 'dippr_106',                                                              'c:5 tc t' ],
    [ 'group_sum',                                                              'counts* values*' ],
    [ 'joback_tb joback_tm joback_vc joback_hf joback_gf joback_hvap joback_hfus', 'sum' ],
    [ 'joback_tc',                                                              'tb sum' ],
    [ 'joback_pc',                                                              'atoms sum' ],
    [ 'joback_cp',                                                              'sums:4 t' ],
    [ 'joback_viscosity',                                                       'mw sums:2 t' ],
);

for my $row (@TABLE) {
    my @specs = split q{ }, $row->[1];
    for my $name ( split q{ }, $row->[0] ) {
        $SPEC{$name} = \@specs;
        for my $twin ( [ $name, 'double' ], [ $name . '_f32', 'float' ] ) {
            my ( $perl_name, $real ) = @{$twin};
            my $c_name = 'rm_chemprops_' . $perl_name;
            *{ qualify_to_ref( $perl_name, __PACKAGE__ ) } = sub {
                return Math::RiceMath::ChemProps::FFI::call( $c_name, $real, \@specs, @_ );
            };
            push @EXPORT_OK, $perl_name;
        }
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
same name; the suffix C<_f32> calls the C entry for C<float>. All coefficients are
inputs of the caller. An array argument is an array reference. The C library is
found with C<RICEMATH_CHEM_PROPS_LIB> (a path), else in C<target/release> under
the repository root.

=head1 FUNCTIONS

Each function is listed with its C<_f32> twin.

=head2 compound

    is_inchikey( $key ) is_inchikey_f32( $key )

=head2 constantinou_gani

    cg_tc( $sum ) cg_tc_f32( $sum )          cg_pc( $sum ) cg_pc_f32( $sum )
    cg_vc( $sum ) cg_vc_f32( $sum )          cg_tb( $sum ) cg_tb_f32( $sum )
    cg_tm( $sum ) cg_tm_f32( $sum )          cg_omega( $sum ) cg_omega_f32( $sum )

=head2 density

    rackett_volume( $tc, $pc, $zra, $t ) rackett_volume_f32( $tc, $pc, $zra, $t )
    rackett_volume_ref( $tc, $zra, $t_ref, $v_ref, $t )
    rackett_volume_ref_f32( $tc, $zra, $t_ref, $v_ref, $t )
    costald_volume( $tc, $v_star, $omega, $t ) costald_volume_f32( $tc, $v_star, $omega, $t )

=head2 dippr

The array C<$c> has 5 numbers, and 4 for C<dippr_102> and C<dippr_105>.

    dippr_100( $c, $t ) dippr_100_f32( $c, $t )  dippr_101( $c, $t ) dippr_101_f32( $c, $t )
    dippr_102( $c, $t ) dippr_102_f32( $c, $t )  dippr_104( $c, $t ) dippr_104_f32( $c, $t )
    dippr_105( $c, $t ) dippr_105_f32( $c, $t )  dippr_107( $c, $t ) dippr_107_f32( $c, $t )
    dippr_106( $c, $tc, $t ) dippr_106_f32( $c, $tc, $t )

=head2 groups

    group_sum( $counts, $values ) group_sum_f32( $counts, $values )

=head2 joback

The array C<$sums> has 4 numbers for C<joback_cp>, and 2 for C<joback_viscosity>.

    joback_tb( $sum ) joback_tb_f32( $sum )  joback_tm( $sum ) joback_tm_f32( $sum )
    joback_vc( $sum ) joback_vc_f32( $sum )  joback_hf( $sum ) joback_hf_f32( $sum )
    joback_gf( $sum ) joback_gf_f32( $sum )  joback_hvap( $sum ) joback_hvap_f32( $sum )
    joback_hfus( $sum ) joback_hfus_f32( $sum )
    joback_tc( $tb, $sum ) joback_tc_f32( $tb, $sum )
    joback_pc( $atoms, $sum ) joback_pc_f32( $atoms, $sum )
    joback_cp( $sums, $t ) joback_cp_f32( $sums, $t )
    joback_viscosity( $mw, $sums, $t ) joback_viscosity_f32( $mw, $sums, $t )

=head1 ERRORS

A call with a non-zero C status throws an object of a subclass of
L<Math::RiceMath::ChemProps::Error> (C<InvalidInput>, C<NoValue>, C<NullPointer>,
C<Panic> or C<UnknownError>) with the fields of the C error detail. A missing C
library throws C<Math::RiceMath::ChemProps::Error::LibraryNotFound>. A wrong count
of arguments or array elements dies with a plain message.

=head1 LICENSE

MIT OR Apache-2.0

=cut
