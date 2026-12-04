#ifndef RICEMATH_XLL_SHAPES
#define RICEMATH_XLL_SHAPES
#define TYPE_scalar "QB$"
#define NAME_scalar "sum"
#define TYPE_bbbb "QBBBB$"
#define NAME_bbbb "tc,pc,omega,t"
#define TYPE_bbbbb "QBBBBB$"
#define NAME_bbbbb "tc,t_ref,h_ref,n,t"
#define TYPE_qb5 "QQB$"
#define NAME_qb5 "c,t"
#define TYPE_qb4 "QQB$"
#define NAME_qb4 "sums,t"
#define TYPE_qbb5 "QQBB$"
#define NAME_qbb5 "c,tc,t"
#define TYPE_bb "QBB$"
#define NAME_bb "pc,psat"
#define TYPE_bqb2 "QBQB$"
#define NAME_bqb2 "mw,sums,t"
#define TYPE_qb7 "QQB$"
#define NAME_qb7 "a,t"
#define TYPE_qb9 "QQB$"
#define NAME_qb9 "a,t"
#define TYPE_qb8 "QQB$"
#define NAME_qb8 "c,t"
#define TYPE_bbb "QBBB$"
#define NAME_bbb "tc,pc,tb"
#define TYPE_qbbb4 "QQBBB$"
#define NAME_qbbb4 "coef,tc,pc,t"
#define TYPE_text "QQ$"
#define NAME_text "key"
#define TYPE_parse "QQ$"
#define NAME_parse "line"
#define TYPE_record "QQB$"
#define NAME_record "record,t"
#define TYPE_group "QQQ$"
#define NAME_group "counts,values"
#endif
UDF(is_inchikey, IS_INCHIKEY, text, "Checks InChIKey syntax; output is dimensionless (0 or 1).")
UDF(cg_tc, CG_TC, scalar, "cg_tc; result in K.")
UDF(cg_pc, CG_PC, scalar, "cg_pc; result in Pa.")
UDF(cg_vc, CG_VC, scalar, "cg_vc; result in m^3/mol.")
UDF(cg_tb, CG_TB, scalar, "cg_tb; result in K.")
UDF(cg_tm, CG_TM, scalar, "cg_tm; result in K.")
UDF(cg_omega, CG_OMEGA, scalar, "cg_omega; result in dimensionless.")
UDF(rackett_volume, RACKETT_VOLUME, bbbb, "rackett_volume; result in m^3/mol.")
UDF(rackett_volume_ref, RACKETT_VOLUME_REF, bbbbb, "rackett_volume_ref; result in m^3/mol.")
UDF(costald_volume, COSTALD_VOLUME, bbbb, "costald_volume; result in m^3/mol.")
UDF(dippr_100, DIPPR_100, qb5, "dippr_100; result in caller coefficient units.")
UDF(dippr_101, DIPPR_101, qb5, "dippr_101; result in caller coefficient units.")
UDF(dippr_102, DIPPR_102, qb4, "dippr_102; result in caller coefficient units.")
UDF(dippr_104, DIPPR_104, qb5, "dippr_104; result in caller coefficient units.")
UDF(dippr_105, DIPPR_105, qb4, "dippr_105; result in caller coefficient units.")
UDF(dippr_106, DIPPR_106, qbb5, "dippr_106; result in caller coefficient units.")
UDF(dippr_107, DIPPR_107, qb5, "dippr_107; result in caller coefficient units.")
UDF(group_sum, GROUP_SUM, group, "group_sum; result in caller contribution units.")
UDF(joback_tb, JOBACK_TB, scalar, "joback_tb; result in K.")
UDF(joback_tm, JOBACK_TM, scalar, "joback_tm; result in K.")
UDF(joback_tc, JOBACK_TC, bb, "joback_tc; result in K.")
UDF(joback_pc, JOBACK_PC, bb, "joback_pc; result in Pa.")
UDF(joback_vc, JOBACK_VC, scalar, "joback_vc; result in m^3/mol.")
UDF(joback_hf, JOBACK_HF, scalar, "joback_hf; result in J/mol.")
UDF(joback_gf, JOBACK_GF, scalar, "joback_gf; result in J/mol.")
UDF(joback_hvap, JOBACK_HVAP, scalar, "joback_hvap; result in J/mol.")
UDF(joback_hfus, JOBACK_HFUS, scalar, "joback_hfus; result in J/mol.")
UDF(joback_cp, JOBACK_CP, qb4, "joback_cp; result in J/(mol K).")
UDF(joback_viscosity, JOBACK_VISCOSITY, bqb2, "joback_viscosity; result in Pa s.")
UDF(lydersen_tc, LYDERSEN_TC, bb, "lydersen_tc; result in K.")
UDF(lydersen_pc, LYDERSEN_PC, bb, "lydersen_pc; result in Pa.")
UDF(lydersen_vc, LYDERSEN_VC, scalar, "lydersen_vc; result in m^3/mol.")
UDF(nasa7_cp_r, NASA7_CP_R, qb7, "nasa7_cp_r; result dimensionless.")
UDF(nasa7_h_rt, NASA7_H_RT, qb7, "nasa7_h_rt; result dimensionless.")
UDF(nasa7_s_r, NASA7_S_R, qb7, "nasa7_s_r; result dimensionless.")
UDF(nasa9_cp_r, NASA9_CP_R, qb9, "nasa9_cp_r; result dimensionless.")
UDF(nasa9_h_rt, NASA9_H_RT, qb9, "nasa9_h_rt; result dimensionless.")
UDF(nasa9_s_r, NASA9_S_R, qb9, "nasa9_s_r; result dimensionless.")
UDF(shomate_cp, SHOMATE_CP, qb8, "shomate_cp; result in J/(mol K).")
UDF(shomate_enthalpy, SHOMATE_ENTHALPY, qb8, "shomate_enthalpy; result in kJ/mol.")
UDF(shomate_entropy, SHOMATE_ENTROPY, qb8, "shomate_entropy; result in J/(mol K).")
UDF(letsou_stiel_viscosity, LETSOU_STIEL_VISCOSITY, bbbbb, "letsou_stiel_viscosity; result in Pa s.")
UDF(chapman_enskog_viscosity, CHAPMAN_ENSKOG_VISCOSITY, bbbb, "chapman_enskog_viscosity; result in Pa s.")
UDF(sato_riedel_conductivity, SATO_RIEDEL_CONDUCTIVITY, bbbb, "sato_riedel_conductivity; result in W/(m K).")
UDF(eucken_conductivity, EUCKEN_CONDUCTIVITY, bbb, "eucken_conductivity; result in W/(m K).")
UDF(eucken_modified_conductivity, EUCKEN_MODIFIED_CONDUCTIVITY, bbb, "eucken_modified_conductivity; result in W/(m K).")
UDF(antoine_pressure, ANTOINE_PRESSURE, bbbb, "antoine_pressure; result in Pa.")
UDF(antoine_temperature, ANTOINE_TEMPERATURE, bbbb, "antoine_temperature; result in K.")
UDF(wagner_pressure, WAGNER_PRESSURE, qbbb4, "wagner_pressure; result in Pa.")
UDF(wagner36_pressure, WAGNER36_PRESSURE, qbbb4, "wagner36_pressure; result in Pa.")
UDF(lee_kesler_pressure, LEE_KESLER_PRESSURE, bbbb, "lee_kesler_pressure; result in Pa.")
UDF(ambrose_walton_pressure, AMBROSE_WALTON_PRESSURE, bbbb, "ambrose_walton_pressure; result in Pa.")
UDF(acentric_factor, ACENTRIC_FACTOR, bb, "acentric_factor; result dimensionless.")
UDF(lee_kesler_acentric, LEE_KESLER_ACENTRIC, bbb, "lee_kesler_acentric; result dimensionless.")
UDF(watson_enthalpy, WATSON_ENTHALPY, bbbbb, "watson_enthalpy; result in the unit of h_ref.")
UDF(pitzer_enthalpy, PITZER_ENTHALPY, bbb, "pitzer_enthalpy; result in J/mol.")
UDF(riedel_enthalpy, RIEDEL_ENTHALPY, bbb, "riedel_enthalpy; result in J/mol.")
UDF(chen_enthalpy, CHEN_ENTHALPY, bbb, "chen_enthalpy; result in J/mol.")
UDF(parse_record, PARSE_RECORD, parse, "parse_record; reads line_len UTF-8 bytes, writes the numeric record (K, caller units).")
UDF(record_eval, RECORD_EVAL, record, "record_eval; result in the unit of the record form.")
