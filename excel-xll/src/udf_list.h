#ifndef RICEMATH_XLL_SHAPES
#define RICEMATH_XLL_SHAPES
#define TYPE_qbbb5 "QQBBB$"
#define TYPE_qbbbb5 "QQBBBB$"
#define TYPE_qbbbbb4 "QQBBBBB$"
#define TYPE_scalar "QB$"
#define TYPE_bbbb "QBBBB$"
#define TYPE_bbbbb "QBBBBB$"
#define TYPE_qb5 "QQB$"
#define TYPE_qb4 "QQB$"
#define TYPE_qbb5 "QQBB$"
#define TYPE_bb "QBB$"
#define TYPE_bqb2 "QBQB$"
#define TYPE_qb7 "QQB$"
#define TYPE_qb9 "QQB$"
#define TYPE_qb8 "QQB$"
#define TYPE_bbb "QBBB$"
#define TYPE_qbbb4 "QQBBB$"
#define TYPE_text "QQ$"
#define TYPE_version "Q$"
#define TYPE_parse "QQ$"
#define TYPE_record "QQB$"
#define TYPE_group "QQQ$"
#define TYPE_u1 "QBB$"
#define TYPE_u2 "QBBBB$"
#define TYPE_u3 "QBBBBBB$"
#define TYPE_u4 "QBBBBBBBB$"
#define TYPE_u5 "QBBBBBBBBBB$"
#define TYPE_ur "QQBB$"
#endif
UDF(is_inchikey, IS_INCHIKEY, text, "key; Checks InChIKey syntax; output is dimensionless (0 or 1).")
UDF(cg_tc, CG_TC, scalar, "sum; cg_tc; result in K.")
UDF(cg_pc, CG_PC, scalar, "sum; cg_pc; result in Pa.")
UDF(cg_vc, CG_VC, scalar, "sum; cg_vc; result in m^3/mol.")
UDF(cg_tb, CG_TB, scalar, "sum; cg_tb; result in K.")
UDF(cg_tm, CG_TM, scalar, "sum; cg_tm; result in K.")
UDF(cg_omega, CG_OMEGA, scalar, "sum; cg_omega; result in dimensionless.")
UDF(rackett_volume, RACKETT_VOLUME, bbbb, "tc,pc,zra,t; rackett_volume; result in m^3/mol.")
UDF(rackett_volume_ref, RACKETT_VOLUME_REF, bbbbb, "tc,zra,t_ref,v_ref,t; rackett_volume_ref; result in m^3/mol.")
UDF(costald_volume, COSTALD_VOLUME, bbbb, "tc,v_star,omega,t; costald_volume; result in m^3/mol.")
UDF(dippr_100, DIPPR_100, qb5, "c,t; dippr_100; result in caller coefficient units.")
UDF(dippr_101, DIPPR_101, qb5, "c,t; dippr_101; result in caller coefficient units.")
UDF(dippr_102, DIPPR_102, qb4, "c,t; dippr_102; result in caller coefficient units.")
UDF(dippr_104, DIPPR_104, qb5, "c,t; dippr_104; result in caller coefficient units.")
UDF(dippr_105, DIPPR_105, qb4, "c,t; dippr_105; result in caller coefficient units.")
UDF(dippr_106, DIPPR_106, qbb5, "c,tc,t; dippr_106; result in caller coefficient units.")
UDF(dippr_107, DIPPR_107, qb5, "c,t; dippr_107; result in caller coefficient units.")
UDF(group_sum, GROUP_SUM, group, "counts,values; group_sum; result in caller contribution units.")
UDF(joback_tb, JOBACK_TB, scalar, "sum; joback_tb; result in K.")
UDF(joback_tm, JOBACK_TM, scalar, "sum; joback_tm; result in K.")
UDF(joback_tc, JOBACK_TC, bb, "tb,sum; joback_tc; result in K.")
UDF(joback_pc, JOBACK_PC, bb, "atoms,sum; joback_pc; result in Pa.")
UDF(joback_vc, JOBACK_VC, scalar, "sum; joback_vc; result in m^3/mol.")
UDF(joback_hf, JOBACK_HF, scalar, "sum; joback_hf; result in J/mol.")
UDF(joback_gf, JOBACK_GF, scalar, "sum; joback_gf; result in J/mol.")
UDF(joback_hvap, JOBACK_HVAP, scalar, "sum; joback_hvap; result in J/mol.")
UDF(joback_hfus, JOBACK_HFUS, scalar, "sum; joback_hfus; result in J/mol.")
UDF(joback_cp, JOBACK_CP, qb4, "sums,t; joback_cp; result in J/(mol K).")
UDF(joback_viscosity, JOBACK_VISCOSITY, bqb2, "mw,sums,t; joback_viscosity; result in Pa s.")
UDF(lydersen_tc, LYDERSEN_TC, bb, "tb,sum; lydersen_tc; result in K.")
UDF(lydersen_pc, LYDERSEN_PC, bb, "mw,sum; lydersen_pc; result in Pa.")
UDF(lydersen_vc, LYDERSEN_VC, scalar, "sum; lydersen_vc; result in m^3/mol.")
UDF(nasa7_cp_r, NASA7_CP_R, qb7, "a,t; nasa7_cp_r; result dimensionless.")
UDF(nasa7_h_rt, NASA7_H_RT, qb7, "a,t; nasa7_h_rt; result dimensionless.")
UDF(nasa7_s_r, NASA7_S_R, qb7, "a,t; nasa7_s_r; result dimensionless.")
UDF(nasa9_cp_r, NASA9_CP_R, qb9, "a,t; nasa9_cp_r; result dimensionless.")
UDF(nasa9_h_rt, NASA9_H_RT, qb9, "a,t; nasa9_h_rt; result dimensionless.")
UDF(nasa9_s_r, NASA9_S_R, qb9, "a,t; nasa9_s_r; result dimensionless.")
UDF(shomate_cp, SHOMATE_CP, qb8, "c,t; shomate_cp; result in J/(mol K).")
UDF(shomate_enthalpy, SHOMATE_ENTHALPY, qb8, "c,t; shomate_enthalpy; result in kJ/mol.")
UDF(shomate_entropy, SHOMATE_ENTROPY, qb8, "c,t; shomate_entropy; result in J/(mol K).")
UDF(letsou_stiel_viscosity, LETSOU_STIEL_VISCOSITY, bbbbb, "tc,pc,omega,mw,t; letsou_stiel_viscosity; result in Pa s.")
UDF(chapman_enskog_viscosity, CHAPMAN_ENSKOG_VISCOSITY, bbbb, "mw,sigma,eps_k,t; chapman_enskog_viscosity; result in Pa s.")
UDF(sato_riedel_conductivity, SATO_RIEDEL_CONDUCTIVITY, bbbb, "tc,tb,mw,t; sato_riedel_conductivity; result in W/(m K).")
UDF(eucken_conductivity, EUCKEN_CONDUCTIVITY, bbb, "mw,cv,eta; eucken_conductivity; result in W/(m K).")
UDF(eucken_modified_conductivity, EUCKEN_MODIFIED_CONDUCTIVITY, bbb, "mw,cv,eta; eucken_modified_conductivity; result in W/(m K).")
UDF(antoine_pressure, ANTOINE_PRESSURE, bbbb, "a,b,c,t; antoine_pressure; result in Pa.")
UDF(antoine_temperature, ANTOINE_TEMPERATURE, bbbb, "a,b,c,p; antoine_temperature; result in K.")
UDF(wagner_pressure, WAGNER_PRESSURE, qbbb4, "coef,tc,pc,t; wagner_pressure; result in Pa.")
UDF(wagner36_pressure, WAGNER36_PRESSURE, qbbb4, "coef,tc,pc,t; wagner36_pressure; result in Pa.")
UDF(lee_kesler_pressure, LEE_KESLER_PRESSURE, bbbb, "tc,pc,omega,t; lee_kesler_pressure; result in Pa.")
UDF(ambrose_walton_pressure, AMBROSE_WALTON_PRESSURE, bbbb, "tc,pc,omega,t; ambrose_walton_pressure; result in Pa.")
UDF(acentric_factor, ACENTRIC_FACTOR, bb, "pc,psat; acentric_factor; result dimensionless.")
UDF(lee_kesler_acentric, LEE_KESLER_ACENTRIC, bbb, "tc,pc,tb; lee_kesler_acentric; result dimensionless.")
UDF(watson_enthalpy, WATSON_ENTHALPY, bbbbb, "tc,t_ref,h_ref,n,t; watson_enthalpy; result in the unit of h_ref.")
UDF(pitzer_enthalpy, PITZER_ENTHALPY, bbb, "tc,omega,t; pitzer_enthalpy; result in J/mol.")
UDF(riedel_enthalpy, RIEDEL_ENTHALPY, bbb, "tc,pc,tb; riedel_enthalpy; result in J/mol.")
UDF(chen_enthalpy, CHEN_ENTHALPY, bbb, "tc,pc,tb; chen_enthalpy; result in J/mol.")
UDF(parse_record, PARSE_RECORD, parse, "line; parse_record; reads line_len UTF-8 bytes, writes the numeric record (K, caller units).")
UDF(record_eval, RECORD_EVAL, record, "record,t; record_eval; result in the unit of the record form.")
UDF(wagner_temperature, WAGNER_TEMPERATURE, qbbbbb4, "coef,tc,pc,p,t_lo,t_hi; wagner_temperature; result in K.")
UDF(wagner36_temperature, WAGNER36_TEMPERATURE, qbbbbb4, "coef,tc,pc,p,t_lo,t_hi; wagner36_temperature; result in K.")
UDF(dippr_100_temperature, DIPPR_100_TEMPERATURE, qbbb5, "c,y,t_lo,t_hi; dippr_100_temperature; result in K.")
UDF(dippr_101_temperature, DIPPR_101_TEMPERATURE, qbbb5, "c,y,t_lo,t_hi; dippr_101_temperature; result in K.")
UDF(dippr_102_temperature, DIPPR_102_TEMPERATURE, qbbb4, "c,y,t_lo,t_hi; dippr_102_temperature; result in K.")
UDF(dippr_104_temperature, DIPPR_104_TEMPERATURE, qbbb5, "c,y,t_lo,t_hi; dippr_104_temperature; result in K.")
UDF(dippr_105_temperature, DIPPR_105_TEMPERATURE, qbbb4, "c,y,t_lo,t_hi; dippr_105_temperature; result in K.")
UDF(dippr_106_temperature, DIPPR_106_TEMPERATURE, qbbbb5, "c,tc,y,t_lo,t_hi; dippr_106_temperature; result in K.")
UDF(dippr_107_temperature, DIPPR_107_TEMPERATURE, qbbb5, "c,y,t_lo,t_hi; dippr_107_temperature; result in K.")
UDF(kay_tc, KAY_TC, group, "x,tc; kay_tc; result in K.")
UDF(kay_pc, KAY_PC, group, "x,pc; kay_pc; result in caller units.")
UDF(kay_omega, KAY_OMEGA, group, "x,omega; kay_omega; result in caller units.")
UDF(lorentz_sigma, LORENTZ_SIGMA, bb, "sigma_i,sigma_j; lorentz_sigma; result in caller units.")
UDF(berthelot_epsilon, BERTHELOT_EPSILON, bbb, "eps_i,eps_j,k_ij; berthelot_epsilon; result in caller units.")
UDF(version, VERSION, version, "; Returns the library version as text.")
