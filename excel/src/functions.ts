import { call, engine } from './engine.ts';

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
