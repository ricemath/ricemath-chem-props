package Math::RiceMath::ChemProps;

use strict;
use warnings;

use Exporter 'import';
use Math::RiceMath::ChemProps::Error ();
use Math::RiceMath::ChemProps::FFI   ();
use Symbol                           qw(qualify_to_ref);

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();
our %SPEC;

# One line per group of functions: the names (the C function is rm_chemprops_<name>,
# and rm_chemprops_<name>_f32 for the twin) and the argument names. "name:N" is an
# array of N numbers, "name*" a list of numbers, "name$" a text.
my @TABLE = (
    [ 'is_inchikey',                             'key$' ],
    [ 'cg_tc cg_pc cg_vc cg_tb cg_tm cg_omega',  'sum' ],
    [ 'rackett_volume',                          'tc pc zra t' ],
    [ 'rackett_volume_ref',                      'tc zra t_ref v_ref t' ],
    [ 'costald_volume',                          'tc v_star omega t' ],
    [ 'dippr_100 dippr_101 dippr_104 dippr_107', 'c:5 t' ],
    [ 'dippr_102 dippr_105',                     'c:4 t' ],
    [ 'dippr_106',                               'c:5 tc t' ],
    [ 'group_sum',                               'counts* values*' ],
    [ 'joback_tb joback_tm joback_vc joback_hf joback_gf joback_hvap joback_hfus', 'sum' ],
    [ 'joback_tc',                                                                 'tb sum' ],
    [ 'joback_pc',                                                                 'atoms sum' ],
    [ 'joback_cp',                                                                 'sums:4 t' ],
    [ 'joback_viscosity',                                                          'mw sums:2 t' ],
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

=head1 DESCRIPTION

Binds the C library of the ricemath crate with L<FFI::Platypus>. Each function has
the arguments of the Rust function of the same name; the suffix C<_f32> calls the C
entry for C<float>. All coefficients are inputs of the caller; an array argument is
an array reference. The C library is found with C<RICEMATH_CHEM_PROPS_LIB> (a path),
else in C<target/release> under the repository root.

=head1 FUNCTIONS

Each function has a twin with the suffix C<_f32>. C<$c> has 5 numbers (4 for
C<dippr_102>, C<dippr_105>); C<$sums> has 4 numbers for C<joback_cp>, 2 for
C<joback_viscosity>.

    is_inchikey( $key )  cg_tc( $sum )  cg_pc( $sum )  cg_vc( $sum )  cg_tb( $sum )
    cg_tm( $sum )  cg_omega( $sum )  rackett_volume( $tc, $pc, $zra, $t )
    rackett_volume_ref( $tc, $zra, $t_ref, $v_ref, $t )
    costald_volume( $tc, $v_star, $omega, $t )
    dippr_100( $c, $t )  dippr_101( $c, $t )  dippr_102( $c, $t )  dippr_104( $c, $t )
    dippr_105( $c, $t )  dippr_106( $c, $tc, $t )  dippr_107( $c, $t )
    group_sum( $counts, $values )
    joback_tb( $sum )  joback_tm( $sum )  joback_vc( $sum )  joback_hf( $sum )
    joback_gf( $sum )  joback_hvap( $sum )  joback_hfus( $sum )  joback_tc( $tb, $sum )
    joback_pc( $atoms, $sum )  joback_cp( $sums, $t )  joback_viscosity( $mw, $sums, $t )

=head1 ERRORS

A non-zero C status throws an object of a subclass of
L<Math::RiceMath::ChemProps::Error> with the fields of the C error detail. A missing
C library throws C<Math::RiceMath::ChemProps::Error::LibraryNotFound>. A wrong count
of arguments or array elements dies with a plain message.

=cut
