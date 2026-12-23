/** Numeric loader record, with the field names of RmChempropsRecord. */
export interface RecordResult {
  readonly present: number;
  readonly form: number;
  readonly count: number;
  readonly tmin: number;
  readonly tmax: number;
  readonly coefficients: readonly number[];
}
export type Result = number | boolean | RecordResult;
export const STATUS: Readonly<{
  OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NULL_POINTER: 3;
  PANIC: 4; UNKNOWN_ERROR: 5; BAD_CALL: 100;
}>;
export class ChemPropsError extends Error {
  constructor(status: number, code: string, input?: string, reason?: string);
  status: number;
  code: string;
  input: string;
  reason: string;
}
export interface Functions {
  wagnerTemperature(coef: readonly number[], tc: number, pc: number, p: number, tLo: number, tHi: number): number;
  wagner36Temperature(coef: readonly number[], tc: number, pc: number, p: number, tLo: number, tHi: number): number;
  dippr100Temperature(c: readonly number[], y: number, tLo: number, tHi: number): number;
  dippr101Temperature(c: readonly number[], y: number, tLo: number, tHi: number): number;
  dippr102Temperature(c: readonly number[], y: number, tLo: number, tHi: number): number;
  dippr104Temperature(c: readonly number[], y: number, tLo: number, tHi: number): number;
  dippr105Temperature(c: readonly number[], y: number, tLo: number, tHi: number): number;
  dippr106Temperature(c: readonly number[], tc: number, y: number, tLo: number, tHi: number): number;
  dippr107Temperature(c: readonly number[], y: number, tLo: number, tHi: number): number;
  kayTc(x: readonly number[], tc: readonly number[]): number;
  kayPc(x: readonly number[], pc: readonly number[]): number;
  kayOmega(x: readonly number[], omega: readonly number[]): number;
  lorentzSigma(sigmaI: number, sigmaJ: number): number;
  berthelotEpsilon(epsI: number, epsJ: number, kIj: number): number;
  call(name: string, args: readonly number[]): Result;
  isInchikey(key: string): boolean;
  cgTc(sum: number): number;
  cgPc(sum: number): number;
  cgVc(sum: number): number;
  cgTb(sum: number): number;
  cgTm(sum: number): number;
  cgOmega(sum: number): number;
  rackettVolume(tc: number, pc: number, zra: number, t: number): number;
  rackettVolumeRef(tc: number, zra: number, tRef: number, vRef: number, t: number): number;
  costaldVolume(tc: number, vStar: number, omega: number, t: number): number;
  dippr100(c: readonly number[], t: number): number;
  dippr101(c: readonly number[], t: number): number;
  dippr102(c: readonly number[], t: number): number;
  dippr104(c: readonly number[], t: number): number;
  dippr105(c: readonly number[], t: number): number;
  dippr106(c: readonly number[], tc: number, t: number): number;
  dippr107(c: readonly number[], t: number): number;
  groupSum(counts: readonly number[], values: readonly number[]): number;
  jobackTb(sum: number): number;
  jobackTm(sum: number): number;
  jobackTc(tb: number, sum: number): number;
  jobackPc(atoms: number, sum: number): number;
  jobackVc(sum: number): number;
  jobackHf(sum: number): number;
  jobackGf(sum: number): number;
  jobackHvap(sum: number): number;
  jobackHfus(sum: number): number;
  jobackCp(sums: readonly number[], t: number): number;
  jobackViscosity(mw: number, sums: readonly number[], t: number): number;
  lydersenTc(tb: number, sum: number): number;
  lydersenPc(mw: number, sum: number): number;
  lydersenVc(sum: number): number;
  nasa7CpR(a: readonly number[], t: number): number;
  nasa7HRt(a: readonly number[], t: number): number;
  nasa7SR(a: readonly number[], t: number): number;
  nasa9CpR(a: readonly number[], t: number): number;
  nasa9HRt(a: readonly number[], t: number): number;
  nasa9SR(a: readonly number[], t: number): number;
  shomateCp(c: readonly number[], t: number): number;
  shomateEnthalpy(c: readonly number[], t: number): number;
  shomateEntropy(c: readonly number[], t: number): number;
  letsouStielViscosity(tc: number, pc: number, omega: number, mw: number, t: number): number;
  chapmanEnskogViscosity(mw: number, sigma: number, epsK: number, t: number): number;
  satoRiedelConductivity(tc: number, tb: number, mw: number, t: number): number;
  euckenConductivity(mw: number, cv: number, eta: number): number;
  euckenModifiedConductivity(mw: number, cv: number, eta: number): number;
  antoinePressure(a: number, b: number, c: number, t: number): number;
  antoineTemperature(a: number, b: number, c: number, p: number): number;
  wagnerPressure(coef: readonly number[], tc: number, pc: number, t: number): number;
  wagner36Pressure(coef: readonly number[], tc: number, pc: number, t: number): number;
  leeKeslerPressure(tc: number, pc: number, omega: number, t: number): number;
  ambroseWaltonPressure(tc: number, pc: number, omega: number, t: number): number;
  acentricFactor(pc: number, psat: number): number;
  leeKeslerAcentric(tc: number, pc: number, tb: number): number;
  watsonEnthalpy(tc: number, tRef: number, hRef: number, n: number, t: number): number;
  pitzerEnthalpy(tc: number, omega: number, t: number): number;
  riedelEnthalpy(tc: number, pc: number, tb: number): number;
  chenEnthalpy(tc: number, pc: number, tb: number): number;
  parseRecord(line: string): RecordResult;
  recordEval(record: RecordResult, t: number): number;
}
export interface ChemPropsModule {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Functions;
  readonly f32: Functions;
}
/** With no argument, loads the chem-props.wasm file packaged next to chem-props.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<ChemPropsModule>;
