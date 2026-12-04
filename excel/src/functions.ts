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
