import { ChemPropsError, STATUS } from "../../wasm/js/chem-props.js";
import { call, engine } from "./engine.ts";

/**
 * Check the syntax of an InChIKey without checking its check digit.
 * @customfunction IS_INCHIKEY
 * @param key Unitless text: 14 uppercase letters, a hyphen, 10 uppercase letters, a hyphen, one uppercase letter.
 * @returns Unitless TRUE if the key has the required form, otherwise FALSE.
 */
export function is_inchikey(key: string): boolean {
  return call(() => engine().f64.isInchikey(key));
}

/**
 * Estimate the Constantinou-Gani critical temperature from a caller contribution sum.
 * @customfunction CG_TC
 * @param sum Unitless contribution sum, finite and greater than zero.
 * @returns Critical temperature in K; negative or nonfinite results are errors.
 */
export function cg_tc(sum: number): number {
  return call(() => engine().f64.cgTc(sum));
}

/**
 * Estimate the Constantinou-Gani critical pressure from a caller contribution sum.
 * @customfunction CG_PC
 * @param sum Unitless contribution sum, finite.
 * @returns Critical pressure in Pa.
 */
export function cg_pc(sum: number): number {
  return call(() => engine().f64.cgPc(sum));
}

/**
 * Estimate the Constantinou-Gani critical volume from a caller contribution sum.
 * @customfunction CG_VC
 * @param sum Contribution sum in the method's units, finite.
 * @returns Critical volume in m^3/mol; negative or nonfinite results are errors.
 */
export function cg_vc(sum: number): number {
  return call(() => engine().f64.cgVc(sum));
}

/** Estimate the Constantinou-Gani boiling temperature.
 * @customfunction CG_TB
 * @param sum Unitless contribution sum, finite and greater than zero.
 * @returns K.
 */
export function cg_tb(sum: number): number {
  return call(() => engine().f64.cgTb(sum));
}
/** Estimate the Constantinou-Gani melting temperature.
 * @customfunction CG_TM
 * @param sum Unitless contribution sum, finite and greater than zero.
 * @returns K.
 */
export function cg_tm(sum: number): number {
  return call(() => engine().f64.cgTm(sum));
}
/** Estimate the Constantinou-Gani acentric factor.
 * @customfunction CG_OMEGA
 * @param sum Unitless contribution sum, finite and greater than zero.
 * @returns Unitless acentric factor.
 */
export function cg_omega(sum: number): number {
  return call(() => engine().f64.cgOmega(sum));
}
/** Estimate saturated liquid volume with Rackett.
 * @customfunction RACKETT_VOLUME
 * @param tc Critical temperature in K, finite and greater than zero.
 * @param pc Critical pressure in Pa, finite and greater than zero.
 * @param zra Unitless Rackett factor, finite and greater than zero.
 * @param t Temperature in K, finite, positive and at most tc.
 * @returns Molar volume in m^3/mol.
 */
export function rackett_volume(tc: number, pc: number, zra: number, t: number): number {
  return call(() => engine().f64.rackettVolume(tc, pc, zra, t));
}
/** Estimate Rackett volume from a reference point.
 * @customfunction RACKETT_VOLUME_REF
 * @param tc Critical temperature in K, finite and greater than zero.
 * @param zra Unitless Rackett factor, finite and greater than zero.
 * @param t_ref Reference temperature in K, finite, positive and at most tc.
 * @param v_ref Reference volume in m^3/mol, finite and greater than zero.
 * @param t Temperature in K, finite, positive and at most tc.
 * @returns Molar volume in m^3/mol.
 */
export function rackett_volume_ref(
  tc: number,
  zra: number,
  t_ref: number,
  v_ref: number,
  t: number,
): number {
  return call(() => engine().f64.rackettVolumeRef(tc, zra, t_ref, v_ref, t));
}
/** Estimate saturated liquid volume with COSTALD.
 * @customfunction COSTALD_VOLUME
 * @param tc Critical temperature in K, finite and greater than zero.
 * @param v_star Characteristic volume in m^3/mol, finite and greater than zero.
 * @param omega Unitless acentric factor, finite.
 * @param t Temperature in K, finite and positive; 0.25 <= t/tc <= 0.95.
 * @returns Molar volume in m^3/mol.
 */
export function costald_volume(tc: number, v_star: number, omega: number, t: number): number {
  return call(() => engine().f64.costaldVolume(tc, v_star, omega, t));
}
/** Evaluate DIPPR form 100 with caller coefficients.
 * @customfunction DIPPR_100
 * @param c Caller coefficients in caller units, 5 finite entries in row order.
 * @param t Temperature in K, finite and positive.
 * @returns Property in the caller coefficients' units.
 */
export function dippr_100(c: number[][], t: number): number {
  return call(() => engine().f64.dippr100(c.flat(), t));
}
/** Evaluate DIPPR form 101 with caller coefficients.
 * @customfunction DIPPR_101
 * @param c Caller coefficients in caller units, 5 finite entries in row order.
 * @param t Temperature in K, finite and positive.
 * @returns Property in the caller coefficients' units.
 */
export function dippr_101(c: number[][], t: number): number {
  return call(() => engine().f64.dippr101(c.flat(), t));
}
/** Evaluate DIPPR form 102 with caller coefficients.
 * @customfunction DIPPR_102
 * @param c Caller coefficients in caller units, 4 finite entries in row order.
 * @param t Temperature in K, finite and positive.
 * @returns Property in the caller coefficients' units.
 */
export function dippr_102(c: number[][], t: number): number {
  return call(() => engine().f64.dippr102(c.flat(), t));
}
/** Evaluate DIPPR form 104 with caller coefficients.
 * @customfunction DIPPR_104
 * @param c Caller coefficients in caller units, 5 finite entries in row order.
 * @param t Temperature in K, finite and positive.
 * @returns Property in the caller coefficients' units.
 */
export function dippr_104(c: number[][], t: number): number {
  return call(() => engine().f64.dippr104(c.flat(), t));
}
/** Evaluate DIPPR form 105 with caller coefficients.
 * @customfunction DIPPR_105
 * @param c Caller coefficients in caller units, 4 finite entries in row order. B and C must be positive.
 * @param t Temperature in K, finite and positive; at most C.
 * @returns Property in the caller coefficients' units.
 */
export function dippr_105(c: number[][], t: number): number {
  return call(() => engine().f64.dippr105(c.flat(), t));
}
/** Evaluate DIPPR form 106 with caller coefficients.
 * @customfunction DIPPR_106
 * @param c Caller coefficients in caller units, 5 finite entries in row order.
 * @param tc Critical temperature in K, finite and greater than zero.
 * @param t Temperature in K, finite and positive; at most tc.
 * @returns Property in the caller coefficients' units.
 */
export function dippr_106(c: number[][], tc: number, t: number): number {
  return call(() => engine().f64.dippr106(c.flat(), tc, t));
}
/** Evaluate DIPPR form 107 with caller coefficients.
 * @customfunction DIPPR_107
 * @param c Caller coefficients in caller units, 5 finite entries in row order. C and E must be positive.
 * @param t Temperature in K, finite and positive.
 * @returns Property in the caller coefficients' units.
 */
export function dippr_107(c: number[][], t: number): number {
  return call(() => engine().f64.dippr107(c.flat(), t));
}
/** Sum caller group contributions in row order.
 * @customfunction GROUP_SUM
 * @param counts Unitless finite nonnegative counts; fractions and empty ranges allowed.
 * @param values Finite contributions in method units, same flattened length as counts.
 * @returns Sum in the contribution units.
 */
export function group_sum(counts: number[][], values: number[][]): number {
  return call(() => engine().f64.groupSum(counts.flat(), values.flat()));
}
/** Estimate Joback boiling temperature from caller contributions.
 * @customfunction JOBACK_TB
 * @param sum Contribution sum in the method's units, finite.
 * @returns K.
 */
export function joback_tb(sum: number): number {
  return call(() => engine().f64.jobackTb(sum));
}
/** Estimate Joback melting temperature from caller contributions.
 * @customfunction JOBACK_TM
 * @param sum Contribution sum in the method's units, finite.
 * @returns K.
 */
export function joback_tm(sum: number): number {
  return call(() => engine().f64.jobackTm(sum));
}
/** Estimate Joback critical temperature from caller contributions.
 * @customfunction JOBACK_TC
 * @param tb Boiling temperature in K, finite and greater than zero.
 * @param sum Contribution sum in the method's units, finite.
 * @returns K.
 */
export function joback_tc(tb: number, sum: number): number {
  return call(() => engine().f64.jobackTc(tb, sum));
}
/** Estimate Joback critical pressure from caller contributions.
 * @customfunction JOBACK_PC
 * @param atoms Unitless atom count, finite and greater than zero.
 * @param sum Contribution sum in the method's units, finite.
 * @returns Pa.
 */
export function joback_pc(atoms: number, sum: number): number {
  return call(() => engine().f64.jobackPc(atoms, sum));
}
/** Estimate Joback critical volume from caller contributions.
 * @customfunction JOBACK_VC
 * @param sum Contribution sum in the method's units, finite.
 * @returns m^3/mol.
 */
export function joback_vc(sum: number): number {
  return call(() => engine().f64.jobackVc(sum));
}
/** Estimate Joback formation enthalpy from caller contributions.
 * @customfunction JOBACK_HF
 * @param sum Contribution sum in the method's units, finite.
 * @returns J/mol.
 */
export function joback_hf(sum: number): number {
  return call(() => engine().f64.jobackHf(sum));
}
/** Estimate Joback formation Gibbs energy from caller contributions.
 * @customfunction JOBACK_GF
 * @param sum Contribution sum in the method's units, finite.
 * @returns J/mol.
 */
export function joback_gf(sum: number): number {
  return call(() => engine().f64.jobackGf(sum));
}
/** Estimate Joback vaporization enthalpy from caller contributions.
 * @customfunction JOBACK_HVAP
 * @param sum Contribution sum in the method's units, finite.
 * @returns J/mol.
 */
export function joback_hvap(sum: number): number {
  return call(() => engine().f64.jobackHvap(sum));
}
/** Estimate Joback fusion enthalpy from caller contributions.
 * @customfunction JOBACK_HFUS
 * @param sum Contribution sum in the method's units, finite.
 * @returns J/mol.
 */
export function joback_hfus(sum: number): number {
  return call(() => engine().f64.jobackHfus(sum));
}
/** Estimate Joback heat capacity from caller contributions.
 * @customfunction JOBACK_CP
 * @param sums Four finite contribution sums in the method's units, in row order.
 * @param t Temperature in K, finite and greater than zero.
 * @returns J/(mol K).
 */
export function joback_cp(sums: number[][], t: number): number {
  return call(() => engine().f64.jobackCp(sums.flat(), t));
}
/** Estimate Joback viscosity from caller contributions.
 * @customfunction JOBACK_VISCOSITY
 * @param mw Molar mass in g/mol, finite and greater than zero.
 * @param sums Two finite contribution sums in the method's units, in row order.
 * @param t Temperature in K, finite and greater than zero.
 * @returns Pa s.
 */
export function joback_viscosity(mw: number, sums: number[][], t: number): number {
  return call(() => engine().f64.jobackViscosity(mw, sums.flat(), t));
}
/** Estimate Lydersen critical temperature from caller contributions.
 * @customfunction LYDERSEN_TC
 * @param tb Boiling temperature in K, finite and greater than zero.
 * @param sum Contribution sum in the method's units, finite.
 * @returns K.
 */
export function lydersen_tc(tb: number, sum: number): number {
  return call(() => engine().f64.lydersenTc(tb, sum));
}
/** Estimate Lydersen critical pressure from caller contributions.
 * @customfunction LYDERSEN_PC
 * @param mw Molar mass in g/mol, finite and greater than zero.
 * @param sum Contribution sum in the method's units, finite.
 * @returns Pa.
 */
export function lydersen_pc(mw: number, sum: number): number {
  return call(() => engine().f64.lydersenPc(mw, sum));
}
/** Estimate Lydersen critical volume from caller contributions.
 * @customfunction LYDERSEN_VC
 * @param sum Contribution sum in the method's units, finite.
 * @returns m^3/mol.
 */
export function lydersen_vc(sum: number): number {
  return call(() => engine().f64.lydersenVc(sum));
}
/** Evaluate NASA7 heat capacity cp/R.
 * @customfunction NASA7_CP_R
 * @param a 7 finite caller coefficients in row order; caller selects temperature range.
 * @param t Temperature in K, finite and positive.
 * @returns Unitless. */
export function nasa7_cp_r(a: number[][], t: number): number {
  return call(() => engine().f64.nasa7CpR(a.flat(), t));
}
/** Evaluate NASA7 enthalpy h/(R t).
 * @customfunction NASA7_H_RT
 * @param a 7 finite caller coefficients in row order; caller selects temperature range.
 * @param t Temperature in K, finite and positive.
 * @returns Unitless. */
export function nasa7_h_rt(a: number[][], t: number): number {
  return call(() => engine().f64.nasa7HRt(a.flat(), t));
}
/** Evaluate NASA7 entropy s/R.
 * @customfunction NASA7_S_R
 * @param a 7 finite caller coefficients in row order; caller selects temperature range.
 * @param t Temperature in K, finite and positive.
 * @returns Unitless. */
export function nasa7_s_r(a: number[][], t: number): number {
  return call(() => engine().f64.nasa7SR(a.flat(), t));
}
/** Evaluate NASA9 heat capacity cp/R.
 * @customfunction NASA9_CP_R
 * @param a 9 finite caller coefficients in row order; caller selects temperature range.
 * @param t Temperature in K, finite and positive.
 * @returns Unitless. */
export function nasa9_cp_r(a: number[][], t: number): number {
  return call(() => engine().f64.nasa9CpR(a.flat(), t));
}
/** Evaluate NASA9 enthalpy h/(R t).
 * @customfunction NASA9_H_RT
 * @param a 9 finite caller coefficients in row order; caller selects temperature range.
 * @param t Temperature in K, finite and positive.
 * @returns Unitless. */
export function nasa9_h_rt(a: number[][], t: number): number {
  return call(() => engine().f64.nasa9HRt(a.flat(), t));
}
/** Evaluate NASA9 entropy s/R.
 * @customfunction NASA9_S_R
 * @param a 9 finite caller coefficients in row order; caller selects temperature range.
 * @param t Temperature in K, finite and positive.
 * @returns Unitless. */
export function nasa9_s_r(a: number[][], t: number): number {
  return call(() => engine().f64.nasa9SR(a.flat(), t));
}
/** Evaluate Shomate heat capacity.
 * @customfunction SHOMATE_CP
 * @param c 8 finite caller coefficients A, B, C, D, E, F, G, H in form units, row order.
 * @param t Temperature in K, finite and positive.
 * @returns J/(mol K). */
export function shomate_cp(c: number[][], t: number): number {
  return call(() => engine().f64.shomateCp(c.flat(), t));
}
/** Evaluate Shomate enthalpy relative to 298.15 K.
 * @customfunction SHOMATE_ENTHALPY
 * @param c 8 finite caller coefficients A, B, C, D, E, F, G, H in form units, row order.
 * @param t Temperature in K, finite and positive.
 * @returns kJ/mol. */
export function shomate_enthalpy(c: number[][], t: number): number {
  return call(() => engine().f64.shomateEnthalpy(c.flat(), t));
}
/** Evaluate Shomate entropy.
 * @customfunction SHOMATE_ENTROPY
 * @param c 8 finite caller coefficients A, B, C, D, E, F, G, H in form units, row order.
 * @param t Temperature in K, finite and positive.
 * @returns J/(mol K). */
export function shomate_entropy(c: number[][], t: number): number {
  return call(() => engine().f64.shomateEntropy(c.flat(), t));
}
/** Estimate Letsou-Stiel liquid viscosity.
 * @customfunction LETSOU_STIEL_VISCOSITY
 * @param tc Critical temperature in K, finite and positive.
 * @param pc Critical pressure in Pa, finite and positive.
 * @param omega Unitless acentric factor, finite.
 * @param mw Molar mass in g/mol, finite and positive.
 * @param t Temperature in K, finite and positive.
 * @returns Pa s. */
export function letsou_stiel_viscosity(
  tc: number,
  pc: number,
  omega: number,
  mw: number,
  t: number,
): number {
  return call(() => engine().f64.letsouStielViscosity(tc, pc, omega, mw, t));
}
/** Estimate Chapman-Enskog gas viscosity.
 * @customfunction CHAPMAN_ENSKOG_VISCOSITY
 * @param mw Molar mass in g/mol, finite and positive.
 * @param sigma Collision diameter in angstrom, finite and positive.
 * @param eps_k Collision energy divided by k in K, finite and positive.
 * @param t Temperature in K, finite and positive.
 * @returns Pa s. */
export function chapman_enskog_viscosity(
  mw: number,
  sigma: number,
  eps_k: number,
  t: number,
): number {
  return call(() => engine().f64.chapmanEnskogViscosity(mw, sigma, eps_k, t));
}
/** Estimate Sato-Riedel liquid conductivity.
 * @customfunction SATO_RIEDEL_CONDUCTIVITY
 * @param tc Critical temperature in K, finite and positive.
 * @param tb Boiling temperature in K, finite, positive and less than tc.
 * @param mw Molar mass in g/mol, finite and positive.
 * @param t Temperature in K, finite and positive. At most tc.
 * @returns W/(m K). */
export function sato_riedel_conductivity(tc: number, tb: number, mw: number, t: number): number {
  return call(() => engine().f64.satoRiedelConductivity(tc, tb, mw, t));
}
/** Estimate Eucken conductivity.
 * @customfunction EUCKEN_CONDUCTIVITY
 * @param mw Molar mass in g/mol, finite and positive.
 * @param cv Heat capacity in J/(mol K), finite and positive.
 * @param eta Viscosity in Pa s, finite and positive.
 * @returns W/(m K). */
export function eucken_conductivity(mw: number, cv: number, eta: number): number {
  return call(() => engine().f64.euckenConductivity(mw, cv, eta));
}
/** Estimate modified Eucken conductivity.
 * @customfunction EUCKEN_MODIFIED_CONDUCTIVITY
 * @param mw Molar mass in g/mol, finite and positive.
 * @param cv Heat capacity in J/(mol K), finite and positive.
 * @param eta Viscosity in Pa s, finite and positive.
 * @returns W/(m K). */
export function eucken_modified_conductivity(mw: number, cv: number, eta: number): number {
  return call(() => engine().f64.euckenModifiedConductivity(mw, cv, eta));
}
/** Evaluate Antoine pressure with caller base-10 coefficients.
 * @customfunction ANTOINE_PRESSURE
 * @param a Base-10 fit coefficient, finite and unitless.
 * @param b Base-10 fit coefficient in fit temperature units, finite; negative allowed.
 * @param c Temperature offset in fit units, finite.
 * @param t Temperature in fit units, finite; t + c > 0.
 * @returns Pressure in fit units. */
export function antoine_pressure(a: number, b: number, c: number, t: number): number {
  return call(() => engine().f64.antoinePressure(a, b, c, t));
}
/** Evaluate Antoine temperature with caller base-10 coefficients.
 * @customfunction ANTOINE_TEMPERATURE
 * @param a Base-10 fit coefficient, finite and unitless.
 * @param b Base-10 fit coefficient in fit temperature units, finite; negative allowed.
 * @param c Temperature offset in fit units, finite.
 * @param p Pressure in fit units, finite and positive; b/(a-log10(p)) > 0.
 * @returns Temperature in fit units. */
export function antoine_temperature(a: number, b: number, c: number, p: number): number {
  return call(() => engine().f64.antoineTemperature(a, b, c, p));
}
/** Evaluate Wagner 2.5-5 vapor pressure.
 * @customfunction WAGNER_PRESSURE
 * @param coef 4 finite unitless caller coefficients A, B, C, D in row order.
 * @param tc Critical temperature in K, finite and positive.
 * @param pc Critical pressure in Pa, finite and positive.
 * @param t Temperature in K, finite and positive. At most tc.
 * @returns Pa. */
export function wagner_pressure(coef: number[][], tc: number, pc: number, t: number): number {
  return call(() => engine().f64.wagnerPressure(coef.flat(), tc, pc, t));
}
/** Evaluate Wagner 3-6 vapor pressure.
 * @customfunction WAGNER36_PRESSURE
 * @param coef 4 finite unitless caller coefficients A, B, C, D in row order.
 * @param tc Critical temperature in K, finite and positive.
 * @param pc Critical pressure in Pa, finite and positive.
 * @param t Temperature in K, finite and positive. At most tc.
 * @returns Pa. */
export function wagner36_pressure(coef: number[][], tc: number, pc: number, t: number): number {
  return call(() => engine().f64.wagner36Pressure(coef.flat(), tc, pc, t));
}
/** Estimate Lee-Kesler vapor pressure.
 * @customfunction LEE_KESLER_PRESSURE
 * @param tc Critical temperature in K, finite and positive.
 * @param pc Critical pressure in Pa, finite and positive.
 * @param omega Unitless acentric factor, finite.
 * @param t Temperature in K, finite and positive. At most tc.
 * @returns Pa. */
export function lee_kesler_pressure(tc: number, pc: number, omega: number, t: number): number {
  return call(() => engine().f64.leeKeslerPressure(tc, pc, omega, t));
}
/** Estimate Ambrose-Walton vapor pressure.
 * @customfunction AMBROSE_WALTON_PRESSURE
 * @param tc Critical temperature in K, finite and positive.
 * @param pc Critical pressure in Pa, finite and positive.
 * @param omega Unitless acentric factor, finite.
 * @param t Temperature in K, finite and positive. At most tc.
 * @returns Pa. */
export function ambrose_walton_pressure(tc: number, pc: number, omega: number, t: number): number {
  return call(() => engine().f64.ambroseWaltonPressure(tc, pc, omega, t));
}
/** Calculate the acentric factor from saturation pressure.
 * @customfunction ACENTRIC_FACTOR
 * @param pc Critical pressure in Pa, finite and positive.
 * @param psat Saturation pressure at 0.7 tc in Pa, finite and positive.
 * @returns Unitless. */
export function acentric_factor(pc: number, psat: number): number {
  return call(() => engine().f64.acentricFactor(pc, psat));
}
/** Estimate the Lee-Kesler acentric factor.
 * @customfunction LEE_KESLER_ACENTRIC
 * @param tc Critical temperature in K, finite and positive.
 * @param pc Critical pressure in Pa, finite and positive.
 * @param tb Boiling temperature at 101325 Pa in K, finite, positive and less than tc.
 * @returns Unitless. */
export function lee_kesler_acentric(tc: number, pc: number, tb: number): number {
  return call(() => engine().f64.leeKeslerAcentric(tc, pc, tb));
}
/** Scale vaporization enthalpy with Watson.
 * @customfunction WATSON_ENTHALPY
 * @param tc Critical temperature in K, finite and positive.
 * @param t_ref Reference temperature in K, finite, positive and less than tc.
 * @param h_ref Reference enthalpy in caller units, finite and positive.
 * @param n Unitless exponent, finite and positive.
 * @param t Temperature in K, finite and positive. At most tc.
 * @returns Enthalpy in h_ref units. */
export function watson_enthalpy(
  tc: number,
  t_ref: number,
  h_ref: number,
  n: number,
  t: number,
): number {
  return call(() => engine().f64.watsonEnthalpy(tc, t_ref, h_ref, n, t));
}
/** Estimate Pitzer vaporization enthalpy.
 * @customfunction PITZER_ENTHALPY
 * @param tc Critical temperature in K, finite and positive.
 * @param omega Unitless acentric factor, finite.
 * @param t Temperature in K, finite and positive. At most tc.
 * @returns J/mol. */
export function pitzer_enthalpy(tc: number, omega: number, t: number): number {
  return call(() => engine().f64.pitzerEnthalpy(tc, omega, t));
}
/** Estimate Riedel boiling-point vaporization enthalpy.
 * @customfunction RIEDEL_ENTHALPY
 * @param tc Critical temperature in K, finite and positive.
 * @param pc Critical pressure in Pa, finite and positive.
 * @param tb Boiling temperature in K, finite, positive and less than tc.
 * @returns J/mol. */
export function riedel_enthalpy(tc: number, pc: number, tb: number): number {
  return call(() => engine().f64.riedelEnthalpy(tc, pc, tb));
}
/** Estimate Chen boiling-point vaporization enthalpy.
 * @customfunction CHEN_ENTHALPY
 * @param tc Critical temperature in K, finite and positive.
 * @param pc Critical pressure in Pa, finite and positive.
 * @param tb Boiling temperature in K, finite, positive and less than tc.
 * @returns J/mol. */
export function chen_enthalpy(tc: number, pc: number, tb: number): number {
  return call(() => engine().f64.chenEnthalpy(tc, pc, tb));
}
/** Parse one caller coefficient line; blank and comment lines produce an absent record.
 * @customfunction PARSE_RECORD
 * @param line Text name;inchikey;cid;property;form;tmin;tmax;coefficients; positive K bounds with tmax > tmin, finite form coefficients.
 * @returns One row: present, form (0 Antoine, 1 Wagner25, 2 Wagner36, 3-9 DIPPR100/101/102/104/105/106/107, 10 NASA7, 11 Shomate), count, tmin, tmax (K), c0..c7 (form units). */
export function parse_record(line: string): number[][] {
  return call(() => {
    const r = engine().f64.parseRecord(line);
    return [[r.present, r.form, r.count, r.tmin, r.tmax, ...r.coefficients]];
  });
}
/** Evaluate a caller coefficient record at a temperature within its bounds.
 * @customfunction RECORD_EVAL
 * @param record Numeric 13-cell row from PARSE_RECORD; present = 1, form integer 0-11, count integer 0-8, positive K bounds, finite coefficients in form units.
 * @param t Temperature in K, finite, positive and within inclusive record bounds.
 * @returns Property in the record form's units. */
export function record_eval(record: number[][], t: number): number {
  return call(() => {
    const [present = NaN, form = NaN, count = NaN, tmin = NaN, tmax = NaN, ...coefficients] =
      record.flat();
    if (
      !Number.isInteger(form) ||
      form < 0 ||
      form > 11 ||
      !Number.isInteger(count) ||
      count < 0 ||
      count > 8
    )
      throw new ChemPropsError(STATUS.BAD_CALL, "bad_call", "record", "invalid form or count");
    return engine().f64.recordEval({ present, form, count, tmin, tmax, coefficients }, t);
  });
}
/** Invert Wagner 2.5-5 vapor pressure for temperature by bracketed bisection.
 * @customfunction WAGNER_TEMPERATURE
 * @param coef 4 finite unitless caller coefficients A, B, C, D in row order.
 * @param tc Critical temperature in K, finite and positive.
 * @param pc Critical pressure in Pa, finite and positive.
 * @param p Pressure in Pa, finite and positive.
 * @param t_lo Lower bracket temperature in K, finite and positive.
 * @param t_hi Upper bracket temperature in K, finite, above t_lo and at most tc.
 * @returns Temperature in K; a pressure outside the bracket is an error. */
export function wagner_temperature(
  coef: number[][],
  tc: number,
  pc: number,
  p: number,
  t_lo: number,
  t_hi: number,
): number {
  return call(() => engine().f64.wagnerTemperature(coef.flat(), tc, pc, p, t_lo, t_hi));
}
/** Invert Wagner 3-6 vapor pressure for temperature by bracketed bisection.
 * @customfunction WAGNER36_TEMPERATURE
 * @param coef 4 finite unitless caller coefficients A, B, C, D in row order.
 * @param tc Critical temperature in K, finite and positive.
 * @param pc Critical pressure in Pa, finite and positive.
 * @param p Pressure in Pa, finite and positive.
 * @param t_lo Lower bracket temperature in K, finite and positive.
 * @param t_hi Upper bracket temperature in K, finite, above t_lo and at most tc.
 * @returns Temperature in K; a pressure outside the bracket is an error. */
export function wagner36_temperature(
  coef: number[][],
  tc: number,
  pc: number,
  p: number,
  t_lo: number,
  t_hi: number,
): number {
  return call(() => engine().f64.wagner36Temperature(coef.flat(), tc, pc, p, t_lo, t_hi));
}
/** Invert DIPPR form 100 for temperature by bracketed bisection.
 * @customfunction DIPPR_100_TEMPERATURE
 * @param c 5 finite caller coefficients in row order, in the caller's units.
 * @param y Property value in the caller coefficients' units, finite.
 * @param t_lo Lower bracket temperature in K, finite and positive.
 * @param t_hi Upper bracket temperature in K, finite and above t_lo.
 * @returns Temperature in K; a value outside the bracket is an error. */
export function dippr_100_temperature(
  c: number[][],
  y: number,
  t_lo: number,
  t_hi: number,
): number {
  return call(() => engine().f64.dippr100Temperature(c.flat(), y, t_lo, t_hi));
}
/** Invert DIPPR form 101 for temperature by bracketed bisection.
 * @customfunction DIPPR_101_TEMPERATURE
 * @param c 5 finite caller coefficients in row order, in the caller's units.
 * @param y Property value in the caller coefficients' units, finite.
 * @param t_lo Lower bracket temperature in K, finite and positive.
 * @param t_hi Upper bracket temperature in K, finite and above t_lo.
 * @returns Temperature in K; a value outside the bracket is an error. */
export function dippr_101_temperature(
  c: number[][],
  y: number,
  t_lo: number,
  t_hi: number,
): number {
  return call(() => engine().f64.dippr101Temperature(c.flat(), y, t_lo, t_hi));
}
/** Invert DIPPR form 102 for temperature by bracketed bisection.
 * @customfunction DIPPR_102_TEMPERATURE
 * @param c 4 finite caller coefficients in row order, in the caller's units.
 * @param y Property value in the caller coefficients' units, finite.
 * @param t_lo Lower bracket temperature in K, finite and positive.
 * @param t_hi Upper bracket temperature in K, finite and above t_lo.
 * @returns Temperature in K; a value outside the bracket is an error. */
export function dippr_102_temperature(
  c: number[][],
  y: number,
  t_lo: number,
  t_hi: number,
): number {
  return call(() => engine().f64.dippr102Temperature(c.flat(), y, t_lo, t_hi));
}
/** Invert DIPPR form 104 for temperature by bracketed bisection.
 * @customfunction DIPPR_104_TEMPERATURE
 * @param c 5 finite caller coefficients in row order, in the caller's units.
 * @param y Property value in the caller coefficients' units, finite.
 * @param t_lo Lower bracket temperature in K, finite and positive.
 * @param t_hi Upper bracket temperature in K, finite and above t_lo.
 * @returns Temperature in K; a value outside the bracket is an error. */
export function dippr_104_temperature(
  c: number[][],
  y: number,
  t_lo: number,
  t_hi: number,
): number {
  return call(() => engine().f64.dippr104Temperature(c.flat(), y, t_lo, t_hi));
}
/** Invert DIPPR form 105 for temperature by bracketed bisection.
 * @customfunction DIPPR_105_TEMPERATURE
 * @param c 4 finite caller coefficients in row order, in the caller's units.
 * @param y Property value in the caller coefficients' units, finite.
 * @param t_lo Lower bracket temperature in K, finite and positive.
 * @param t_hi Upper bracket temperature in K, finite and above t_lo.
 * @returns Temperature in K; a value outside the bracket is an error. */
export function dippr_105_temperature(
  c: number[][],
  y: number,
  t_lo: number,
  t_hi: number,
): number {
  return call(() => engine().f64.dippr105Temperature(c.flat(), y, t_lo, t_hi));
}
/** Invert DIPPR form 106 for temperature by bracketed bisection.
 * @customfunction DIPPR_106_TEMPERATURE
 * @param c 5 finite caller coefficients in row order, in the caller's units.
 * @param tc Critical temperature in K, finite and positive.
 * @param y Property value in the caller coefficients' units, finite.
 * @param t_lo Lower bracket temperature in K, finite and positive.
 * @param t_hi Upper bracket temperature in K, finite and above t_lo.
 * @returns Temperature in K; a value outside the bracket is an error. */
export function dippr_106_temperature(
  c: number[][],
  tc: number,
  y: number,
  t_lo: number,
  t_hi: number,
): number {
  return call(() => engine().f64.dippr106Temperature(c.flat(), tc, y, t_lo, t_hi));
}
/** Invert DIPPR form 107 for temperature by bracketed bisection.
 * @customfunction DIPPR_107_TEMPERATURE
 * @param c 5 finite caller coefficients in row order, in the caller's units.
 * @param y Property value in the caller coefficients' units, finite.
 * @param t_lo Lower bracket temperature in K, finite and positive.
 * @param t_hi Upper bracket temperature in K, finite and above t_lo.
 * @returns Temperature in K; a value outside the bracket is an error. */
export function dippr_107_temperature(
  c: number[][],
  y: number,
  t_lo: number,
  t_hi: number,
): number {
  return call(() => engine().f64.dippr107Temperature(c.flat(), y, t_lo, t_hi));
}
/** Combine mole-fraction-weighted critical temperature in K with Kay's rule.
 * @customfunction KAY_TC
 * @param x Mole fractions in one row or column, finite, nonnegative, summing to 1.
 * @param tc Pure-component values, same count and order as x, in K.
 * @returns Mixture value in the units of tc. */
export function kay_tc(x: number[][], tc: number[][]): number {
  return call(() => engine().f64.kayTc(x.flat(), tc.flat()));
}
/** Combine mole-fraction-weighted critical pressure in Pa with Kay's rule.
 * @customfunction KAY_PC
 * @param x Mole fractions in one row or column, finite, nonnegative, summing to 1.
 * @param pc Pure-component values, same count and order as x, in Pa.
 * @returns Mixture value in the units of pc. */
export function kay_pc(x: number[][], pc: number[][]): number {
  return call(() => engine().f64.kayPc(x.flat(), pc.flat()));
}
/** Combine mole-fraction-weighted unitless acentric factor with Kay's rule.
 * @customfunction KAY_OMEGA
 * @param x Mole fractions in one row or column, finite, nonnegative, summing to 1.
 * @param omega Pure-component values, same count and order as x, in unitless.
 * @returns Mixture value in the units of omega. */
export function kay_omega(x: number[][], omega: number[][]): number {
  return call(() => engine().f64.kayOmega(x.flat(), omega.flat()));
}
/** Combine two Lennard-Jones diameters with the Lorentz rule.
 * @customfunction LORENTZ_SIGMA
 * @param sigma_i Diameter of component i, finite and positive, in caller units.
 * @param sigma_j Diameter of component j, finite and positive, in the same units.
 * @returns Combined diameter in the caller's units. */
export function lorentz_sigma(sigma_i: number, sigma_j: number): number {
  return call(() => engine().f64.lorentzSigma(sigma_i, sigma_j));
}
/** Combine two Lennard-Jones well depths with the Berthelot rule.
 * @customfunction BERTHELOT_EPSILON
 * @param eps_i Well depth of component i, finite and nonnegative, in caller units.
 * @param eps_j Well depth of component j, finite and nonnegative, in the same units.
 * @param k_ij Unitless binary interaction parameter, finite and below 1.
 * @returns Combined well depth in the caller's units. */
export function berthelot_epsilon(eps_i: number, eps_j: number, k_ij: number): number {
  return call(() => engine().f64.berthelotEpsilon(eps_i, eps_j, k_ij));
}
