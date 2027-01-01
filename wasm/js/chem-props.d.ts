import type { NumberForms } from './number-forms.js';
export type { Ratio, RatioInput } from './number-forms.js';
/** Numeric loader record, with the field names of RmChempropsRecord. */
export interface RecordResult {
  readonly present: number;
  readonly form: number;
  readonly count: number;
  readonly tmin: number;
  readonly tmax: number;
  readonly coefficients: readonly number[];
}
/** A number with its standard deviation. A plain number means exact. */
export interface Measured { readonly value: number; readonly stdDev: number; }
export type Measurable = number | Measured;
/** Result of a call with uncertain inputs. */
export interface UncertainResult {
  readonly value: number;
  readonly stdDev: number;
  /** Partial derivatives in argument order (the scalar arguments only). */
  readonly gradient: readonly number[];
  /** `['near_limit']` when an input interval of two standard deviations leaves its range. */
  readonly warnings: readonly string[];
  /** The input names of the warnings. */
  readonly nearLimitInputs: readonly string[];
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
export interface Functions extends NumberForms {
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
  lorentzSigma(sigmaI: Measurable, sigmaJ: Measurable): UncertainResult;
  berthelotEpsilon(epsI: number, epsJ: number, kIj: number): number;
  berthelotEpsilon(epsI: Measurable, epsJ: Measurable, kIj: Measurable): UncertainResult;
  propagate(name: string, values: readonly (Measurable | RecordResult)[], correlation?: readonly (readonly number[])[]): UncertainResult;
  call(name: string, args: readonly number[]): Result;
  isInchikey(key: string): boolean;
  cgTc(sum: number): number;
  cgTc(sum: Measurable): UncertainResult;
  cgPc(sum: number): number;
  cgPc(sum: Measurable): UncertainResult;
  cgVc(sum: number): number;
  cgVc(sum: Measurable): UncertainResult;
  cgTb(sum: number): number;
  cgTb(sum: Measurable): UncertainResult;
  cgTm(sum: number): number;
  cgTm(sum: Measurable): UncertainResult;
  cgOmega(sum: number): number;
  cgOmega(sum: Measurable): UncertainResult;
  rackettVolume(tc: number, pc: number, zra: number, t: number): number;
  rackettVolume(tc: Measurable, pc: Measurable, zra: Measurable, t: Measurable): UncertainResult;
  rackettVolumeRef(tc: number, zra: number, tRef: number, vRef: number, t: number): number;
  rackettVolumeRef(tc: Measurable, zra: Measurable, tRef: Measurable, vRef: Measurable, t: Measurable): UncertainResult;
  costaldVolume(tc: number, vStar: number, omega: number, t: number): number;
  costaldVolume(tc: Measurable, vStar: Measurable, omega: Measurable, t: Measurable): UncertainResult;
  dippr100(c: readonly number[], t: number): number;
  dippr101(c: readonly number[], t: number): number;
  dippr102(c: readonly number[], t: number): number;
  dippr104(c: readonly number[], t: number): number;
  dippr105(c: readonly number[], t: number): number;
  dippr106(c: readonly number[], tc: number, t: number): number;
  dippr107(c: readonly number[], t: number): number;
  groupSum(counts: readonly number[], values: readonly number[]): number;
  jobackTb(sum: number): number;
  jobackTb(sum: Measurable): UncertainResult;
  jobackTm(sum: number): number;
  jobackTm(sum: Measurable): UncertainResult;
  jobackTc(tb: number, sum: number): number;
  jobackTc(tb: Measurable, sum: Measurable): UncertainResult;
  jobackPc(atoms: number, sum: number): number;
  jobackPc(atoms: Measurable, sum: Measurable): UncertainResult;
  jobackVc(sum: number): number;
  jobackVc(sum: Measurable): UncertainResult;
  jobackHf(sum: number): number;
  jobackHf(sum: Measurable): UncertainResult;
  jobackGf(sum: number): number;
  jobackGf(sum: Measurable): UncertainResult;
  jobackHvap(sum: number): number;
  jobackHvap(sum: Measurable): UncertainResult;
  jobackHfus(sum: number): number;
  jobackHfus(sum: Measurable): UncertainResult;
  jobackCp(sums: readonly number[], t: number): number;
  jobackViscosity(mw: number, sums: readonly number[], t: number): number;
  lydersenTc(tb: number, sum: number): number;
  lydersenTc(tb: Measurable, sum: Measurable): UncertainResult;
  lydersenPc(mw: number, sum: number): number;
  lydersenPc(mw: Measurable, sum: Measurable): UncertainResult;
  lydersenVc(sum: number): number;
  lydersenVc(sum: Measurable): UncertainResult;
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
  letsouStielViscosity(tc: Measurable, pc: Measurable, omega: Measurable, mw: Measurable, t: Measurable): UncertainResult;
  chapmanEnskogViscosity(mw: number, sigma: number, epsK: number, t: number): number;
  chapmanEnskogViscosity(mw: Measurable, sigma: Measurable, epsK: Measurable, t: Measurable): UncertainResult;
  satoRiedelConductivity(tc: number, tb: number, mw: number, t: number): number;
  satoRiedelConductivity(tc: Measurable, tb: Measurable, mw: Measurable, t: Measurable): UncertainResult;
  euckenConductivity(mw: number, cv: number, eta: number): number;
  euckenConductivity(mw: Measurable, cv: Measurable, eta: Measurable): UncertainResult;
  euckenModifiedConductivity(mw: number, cv: number, eta: number): number;
  euckenModifiedConductivity(mw: Measurable, cv: Measurable, eta: Measurable): UncertainResult;
  antoinePressure(a: number, b: number, c: number, t: number): number;
  antoinePressure(a: Measurable, b: Measurable, c: Measurable, t: Measurable): UncertainResult;
  antoineTemperature(a: number, b: number, c: number, p: number): number;
  antoineTemperature(a: Measurable, b: Measurable, c: Measurable, p: Measurable): UncertainResult;
  wagnerPressure(coef: readonly number[], tc: number, pc: number, t: number): number;
  wagner36Pressure(coef: readonly number[], tc: number, pc: number, t: number): number;
  leeKeslerPressure(tc: number, pc: number, omega: number, t: number): number;
  leeKeslerPressure(tc: Measurable, pc: Measurable, omega: Measurable, t: Measurable): UncertainResult;
  ambroseWaltonPressure(tc: number, pc: number, omega: number, t: number): number;
  ambroseWaltonPressure(tc: Measurable, pc: Measurable, omega: Measurable, t: Measurable): UncertainResult;
  acentricFactor(pc: number, psat: number): number;
  acentricFactor(pc: Measurable, psat: Measurable): UncertainResult;
  leeKeslerAcentric(tc: number, pc: number, tb: number): number;
  leeKeslerAcentric(tc: Measurable, pc: Measurable, tb: Measurable): UncertainResult;
  watsonEnthalpy(tc: number, tRef: number, hRef: number, n: number, t: number): number;
  watsonEnthalpy(tc: Measurable, tRef: Measurable, hRef: Measurable, n: Measurable, t: Measurable): UncertainResult;
  pitzerEnthalpy(tc: number, omega: number, t: number): number;
  pitzerEnthalpy(tc: Measurable, omega: Measurable, t: Measurable): UncertainResult;
  riedelEnthalpy(tc: number, pc: number, tb: number): number;
  riedelEnthalpy(tc: Measurable, pc: Measurable, tb: Measurable): UncertainResult;
  chenEnthalpy(tc: number, pc: number, tb: number): number;
  chenEnthalpy(tc: Measurable, pc: Measurable, tb: Measurable): UncertainResult;
  parseRecord(line: string): RecordResult;
  recordEval(record: RecordResult, t: number): number;
  recordEval(record: RecordResult, t: Measurable): UncertainResult;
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
