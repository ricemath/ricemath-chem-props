package Math::RiceMath::ChemProps;

use strict;
use warnings;

use Exporter 'import';
use Math::RiceMath::ChemProps::Error ();
use Math::RiceMath::ChemProps::FFI   ();
use Symbol                           qw(qualify_to_ref);

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = ();
our %SPEC;

# Names (C function rm_chemprops_<name>[_f32]) and arguments: name:N array of N, name* list, name$ text.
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
    [ 'lydersen_tc',                                                               'tb sum' ],
    [ 'lydersen_pc',                                                               'mw sum' ],
    [ 'lydersen_vc',                                                               'sum' ],
    [ 'nasa7_cp_r nasa7_h_rt nasa7_s_r',                                           'a:7 t' ],
    [ 'nasa9_cp_r nasa9_h_rt nasa9_s_r',                                           'a:9 t' ],
    [ 'shomate_cp shomate_enthalpy shomate_entropy',                               'c:8 t' ],
    [ 'letsou_stiel_viscosity',                            'tc pc omega mw t' ],
    [ 'chapman_enskog_viscosity',                          'mw sigma eps_k t' ],
    [ 'sato_riedel_conductivity',                          'tc tb mw t' ],
    [ 'eucken_conductivity eucken_modified_conductivity',  'mw cv eta' ],
    [ 'antoine_pressure',                                  'a b c t' ],
    [ 'antoine_temperature',                               'a b c p' ],
    [ 'wagner_pressure wagner36_pressure',                 'coef:4 tc pc t' ],
    [ 'parse_record',                                      'line$' ],
    [ 'record_eval',                                       'record@ t' ],
    [ 'lee_kesler_pressure ambrose_walton_pressure',       'tc pc omega t' ],
    [ 'acentric_factor',                                   'pc psat' ],
    [ 'lee_kesler_acentric riedel_enthalpy chen_enthalpy', 'tc pc tb' ],
    [ 'watson_enthalpy',                                   'tc t_ref h_ref n t' ],
    [ 'pitzer_enthalpy',                                   'tc omega t' ],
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
else by the search order of C<Math::RiceMath::ChemProps::FFI>: C<Alien::RiceMath>, the share directory, C<FFI::CheckLib>, system directories, then C<target/release> under the repository root.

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

    lydersen_tc( $tb, $sum )  lydersen_pc( $mw, $sum )  lydersen_vc( $sum )
    nasa7_cp_r( $a, $t )  nasa7_h_rt( $a, $t )  nasa7_s_r( $a, $t )
    nasa9_cp_r( $a, $t )  nasa9_h_rt( $a, $t )  nasa9_s_r( $a, $t )
    shomate_cp( $c, $t )  shomate_enthalpy( $c, $t )  shomate_entropy( $c, $t )
    letsou_stiel_viscosity( $tc, $pc, $omega, $mw, $t )
    chapman_enskog_viscosity( $mw, $sigma, $eps_k, $t )
    sato_riedel_conductivity( $tc, $tb, $mw, $t )
    eucken_conductivity( $mw, $cv, $eta )  eucken_modified_conductivity( $mw, $cv, $eta )
    antoine_pressure( $a, $b, $c, $t )  antoine_temperature( $a, $b, $c, $p )
    wagner_pressure( $coef, $tc, $pc, $t )  wagner36_pressure( $coef, $tc, $pc, $t )
    parse_record( $line )  record_eval( $record, $t )
    lee_kesler_pressure( $tc, $pc, $omega, $t )
    ambrose_walton_pressure( $tc, $pc, $omega, $t )
    acentric_factor( $pc, $psat )  lee_kesler_acentric( $tc, $pc, $tb )
    watson_enthalpy( $tc, $t_ref, $h_ref, $n, $t )  pitzer_enthalpy( $tc, $omega, $t )
    riedel_enthalpy( $tc, $pc, $tb )  chen_enthalpy( $tc, $pc, $tb )

NASA arrays have 7 or 9 elements, Shomate arrays 8, and Wagner arrays 4.
Temperatures are K, pressures Pa, molar mass g/mol, viscosity Pa s, and
conductivity W/(m K). NASA outputs are dimensionless; Shomate heat capacity and
entropy use J/(mol K), enthalpy kJ/mol. Vaporization enthalpy uses J/mol.
Antoine uses caller coefficient units. Chapman-Enskog takes C<$sigma> in angstrom
and C<$eps_k> in K. Inputs follow the corresponding Rust function's domain rules.

C<parse_record> returns a numeric record object with accessors C<present>, C<form>,
C<count>, C<tmin>, C<tmax>, and C<coefficients> (an array reference of 8 doubles).
It takes a UTF-8 text line in the core loader's semicolon-separated format.
Blank and comment lines return a zeroed record with C<present> equal to 0;
C<record_eval> requires a parsed record with C<present> equal to 1. Form codes
0 through 11 are Antoine, Wagner25, Wagner36, Dippr100, Dippr101, Dippr102,
Dippr104, Dippr105, Dippr106, Dippr107, Nasa7, and Shomate. Both parser twins
store coefficients and bounds as doubles; C<record_eval_f32> rounds only the
input temperature and the result to float. Records own their numeric fields.

=head1 ERRORS

A non-zero C status throws an object of a subclass of
L<Math::RiceMath::ChemProps::Error> with the fields of the C error detail. A missing
C library throws C<Math::RiceMath::ChemProps::Error::LibraryNotFound>. A wrong count
of arguments or array elements dies with a plain message.

=cut
