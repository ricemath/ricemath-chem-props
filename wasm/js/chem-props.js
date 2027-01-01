import { installNumberForms } from './number-forms.js';
/** @typedef {import('./chem-props.js').Functions} Functions */
/** @typedef {import('./chem-props.js').RecordResult} RecordResult */
/** @typedef {number | boolean | RecordResult} Result */

/** C error kinds; located statuses also encode the parameter position. */
export const STATUS = Object.freeze({
  OK: 0, INVALID_INPUT: 1, NO_VALUE: 2, NULL_POINTER: 3,
  PANIC: 4, UNKNOWN_ERROR: 5, BAD_CALL: 100,
});

/** A module failure, preserving its encoded C status and detail texts. */
export class ChemPropsError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input = '', reason = '') {
    super(`${code}${input ? `: ${input}` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'ChemPropsError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Member, module function name, and arguments in signature order.
/** @type {readonly (readonly [string, string, string])[]} */
const MEMBERS = [
  ['isInchikey', 'is_inchikey', 'key'],
  ['cgTc', 'cg_tc', 'sum'],
  ['cgPc', 'cg_pc', 'sum'],
  ['cgVc', 'cg_vc', 'sum'],
  ['cgTb', 'cg_tb', 'sum'],
  ['cgTm', 'cg_tm', 'sum'],
  ['cgOmega', 'cg_omega', 'sum'],
  ['rackettVolume', 'rackett_volume', 'tc pc zra t'],
  ['rackettVolumeRef', 'rackett_volume_ref', 'tc zra t_ref v_ref t'],
  ['costaldVolume', 'costald_volume', 'tc v_star omega t'],
  ['dippr100', 'dippr_100', 'c t'],
  ['dippr101', 'dippr_101', 'c t'],
  ['dippr102', 'dippr_102', 'c t'],
  ['dippr104', 'dippr_104', 'c t'],
  ['dippr105', 'dippr_105', 'c t'],
  ['dippr106', 'dippr_106', 'c tc t'],
  ['dippr107', 'dippr_107', 'c t'],
  ['groupSum', 'group_sum', 'counts values'],
  ['jobackTb', 'joback_tb', 'sum'],
  ['jobackTm', 'joback_tm', 'sum'],
  ['jobackTc', 'joback_tc', 'tb sum'],
  ['jobackPc', 'joback_pc', 'atoms sum'],
  ['jobackVc', 'joback_vc', 'sum'],
  ['jobackHf', 'joback_hf', 'sum'],
  ['jobackGf', 'joback_gf', 'sum'],
  ['jobackHvap', 'joback_hvap', 'sum'],
  ['jobackHfus', 'joback_hfus', 'sum'],
  ['jobackCp', 'joback_cp', 'sums t'],
  ['jobackViscosity', 'joback_viscosity', 'mw sums t'],
  ['lydersenTc', 'lydersen_tc', 'tb sum'],
  ['lydersenPc', 'lydersen_pc', 'mw sum'],
  ['lydersenVc', 'lydersen_vc', 'sum'],
  ['nasa7CpR', 'nasa7_cp_r', 'a t'],
  ['nasa7HRt', 'nasa7_h_rt', 'a t'],
  ['nasa7SR', 'nasa7_s_r', 'a t'],
  ['nasa9CpR', 'nasa9_cp_r', 'a t'],
  ['nasa9HRt', 'nasa9_h_rt', 'a t'],
  ['nasa9SR', 'nasa9_s_r', 'a t'],
  ['shomateCp', 'shomate_cp', 'c t'],
  ['shomateEnthalpy', 'shomate_enthalpy', 'c t'],
  ['shomateEntropy', 'shomate_entropy', 'c t'],
  ['letsouStielViscosity', 'letsou_stiel_viscosity', 'tc pc omega mw t'],
  ['chapmanEnskogViscosity', 'chapman_enskog_viscosity', 'mw sigma eps_k t'],
  ['satoRiedelConductivity', 'sato_riedel_conductivity', 'tc tb mw t'],
  ['euckenConductivity', 'eucken_conductivity', 'mw cv eta'],
  ['euckenModifiedConductivity', 'eucken_modified_conductivity', 'mw cv eta'],
  ['antoinePressure', 'antoine_pressure', 'a b c t'],
  ['antoineTemperature', 'antoine_temperature', 'a b c p'],
  ['wagnerPressure', 'wagner_pressure', 'coef tc pc t'],
  ['wagner36Pressure', 'wagner36_pressure', 'coef tc pc t'],
  ['leeKeslerPressure', 'lee_kesler_pressure', 'tc pc omega t'],
  ['ambroseWaltonPressure', 'ambrose_walton_pressure', 'tc pc omega t'],
  ['acentricFactor', 'acentric_factor', 'pc psat'],
  ['leeKeslerAcentric', 'lee_kesler_acentric', 'tc pc tb'],
  ['watsonEnthalpy', 'watson_enthalpy', 'tc t_ref h_ref n t'],
  ['pitzerEnthalpy', 'pitzer_enthalpy', 'tc omega t'],
  ['riedelEnthalpy', 'riedel_enthalpy', 'tc pc tb'],
  ['chenEnthalpy', 'chen_enthalpy', 'tc pc tb'],
  ['parseRecord', 'parse_record', 'line'],
  ['recordEval', 'record_eval', 'record t'],
  ['wagnerTemperature', 'wagner_temperature', 'coef tc pc p t_lo t_hi'],
  ['wagner36Temperature', 'wagner36_temperature', 'coef tc pc p t_lo t_hi'],
  ['dippr100Temperature', 'dippr_100_temperature', 'c y t_lo t_hi'],
  ['dippr101Temperature', 'dippr_101_temperature', 'c y t_lo t_hi'],
  ['dippr102Temperature', 'dippr_102_temperature', 'c y t_lo t_hi'],
  ['dippr104Temperature', 'dippr_104_temperature', 'c y t_lo t_hi'],
  ['dippr105Temperature', 'dippr_105_temperature', 'c y t_lo t_hi'],
  ['dippr106Temperature', 'dippr_106_temperature', 'c tc y t_lo t_hi'],
  ['dippr107Temperature', 'dippr_107_temperature', 'c y t_lo t_hi'],
  ['kayTc', 'kay_tc', 'x tc'],
  ['kayPc', 'kay_pc', 'x pc'],
  ['kayOmega', 'kay_omega', 'x omega'],
  ['lorentzSigma', 'lorentz_sigma', 'sigma_i sigma_j'],
  ['berthelotEpsilon', 'berthelot_epsilon', 'eps_i eps_j k_ij'],
];

/** Functions whose real arguments (all of them, or the last one for record_eval) accept uncertainty. */
const UNCERTAIN_NAMES = new Set([
  'cg_tc', 'cg_pc', 'cg_vc', 'cg_tb', 'cg_tm', 'cg_omega', 'rackett_volume', 'rackett_volume_ref',
  'costald_volume', 'joback_tb', 'joback_tm', 'joback_tc', 'joback_pc', 'joback_vc', 'joback_hf',
  'joback_gf', 'joback_hvap', 'joback_hfus', 'lydersen_tc', 'lydersen_pc', 'lydersen_vc',
  'letsou_stiel_viscosity', 'chapman_enskog_viscosity', 'sato_riedel_conductivity',
  'eucken_conductivity', 'eucken_modified_conductivity', 'antoine_pressure', 'antoine_temperature',
  'lee_kesler_pressure', 'ambrose_walton_pressure', 'acentric_factor', 'lee_kesler_acentric',
  'watson_enthalpy', 'pitzer_enthalpy', 'riedel_enthalpy', 'chen_enthalpy', 'record_eval',
  'lorentz_sigma', 'berthelot_epsilon',
]);

const UNCERTAIN_OBJECT = 'a RiceMath Uncertain object is not accepted: turning it into a { value, stdDev } '
  + 'record drops its correlations with other numbers, so the result stdDev would be wrong. '
  + 'Pass { value, stdDev } records and give the correlation matrix to propagate()';

/**
 * Read one argument as [value, stdDev] after the plain path found a nonnumber.
 * @param {unknown} v @param {string} input @returns {readonly [number, number]}
 */
function measuredOf(v, input) {
  if (typeof v === 'number') return [v, 0];
  if (v !== null && typeof v === 'object') {
    const o = /** @type {Record<string, unknown>} */ (v);
    if ('stdDev' in o && typeof o.value === 'number') {
      if (typeof o.stdDev !== 'number') {
        throw new ChemPropsError(STATUS.INVALID_INPUT, 'invalid_input', 'std_dev',
          `stdDev of ${input} must be a number`);
      }
      return [o.value, o.stdDev];
    }
    if (o.constructor?.name === 'Uncertain' || 'std_dev' in o) {
      throw new ChemPropsError(STATUS.INVALID_INPUT, 'invalid_input', input, UNCERTAIN_OBJECT);
    }
  }
  throw new ChemPropsError(STATUS.BAD_CALL, 'bad_call', input, 'expected a number or { value, stdDev }');
}

/** File name of the module that the npm package ships next to this file. */
const PACKAGED_WASM = 'chem-props.wasm';

/**
 * Read the packaged module: node:fs/promises for a file: URL (Node), fetch otherwise (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  if (url.protocol !== 'file:') return (await fetch(url)).arrayBuffer();
  // Specifiers in variables: the type check of this file has no Node module types.
  const fsName = 'node:fs/promises';
  const urlName = 'node:url';
  const { readFile } = await import(fsName);
  const { fileURLToPath } = await import(urlName);
  return /** @type {ArrayBufferView} */ (await readFile(fileURLToPath(url)));
}

/**
 * Instantiate caller-supplied bytes or a compiled module. With no argument, load the
 * `chem-props.wasm` file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [given]
 * @returns {Promise<import('./chem-props.js').ChemPropsModule>}
 */
export async function load(given) {
  const source = given === undefined ? await packagedBytes() : given;
  // WebAssembly.Module is structurally empty, so the instanceof test narrows `source` to never.
  const bytes = /** @type {ArrayBuffer | ArrayBufferView} */ (source);
  const module = source instanceof WebAssembly.Module ? source : await WebAssembly.compile(
    ArrayBuffer.isView(bytes)
      ? new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.byteLength).slice().buffer
      : bytes,
  );
  const { exports } = await WebAssembly.instantiate(module);
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {...number} args @returns {number} */
  const abi = (name, ...args) => {
    const fn = /** @type {(...values: number[]) => number} */ (exports[`rm_chemprops_wasm_${name}`]);
    return fn(...args);
  };
  /** @param {number} pointer @returns {string} */
  const text = (pointer) => {
    const bytes = new Uint8Array(memory.buffer);
    let end = pointer;
    while (bytes[end] !== 0 && end < bytes.length) end++;
    return new TextDecoder().decode(bytes.subarray(pointer, end));
  };
  const functionNames = Object.freeze(Array.from(
    { length: abi('function_count') }, (_, n) => text(abi('function_name', n)),
  ));
  const numbers = new Map(functionNames.map((name, n) => [name, n]));
  /** @param {string} reason @returns {never} */
  const badCall = (reason) => { throw new ChemPropsError(STATUS.BAD_CALL, 'bad_call', '', reason); };
  /** @param {boolean} single @returns {Functions} */
  const precision = (single) => {
    /** @param {string} name @param {readonly number[]} args @returns {Result} */
    const call = (name, args) => {
      const number = numbers.get(name);
      if (number === undefined) return badCall(`unknown function: ${name}`);
      if (args.length > 16777216) return badCall('argument limit');
      const pointer = abi('args', args.length);
      if (!pointer) return badCall('argument buffer');
      new Float64Array(memory.buffer, pointer, args.length).set(args);
      const status = abi(single ? 'call_f32' : 'call', number);
      if (status !== STATUS.OK) {
        const detail = abi('error_ptr');
        throw new ChemPropsError(status, text(abi('status_name', status)),
          text(detail + 48), text(detail + 80));
      }
      const resultPointer = abi('result_ptr');
      const length = abi('result_len');
      const result = new Float64Array(memory.buffer, resultPointer, length);
      if (name === 'is_inchikey') return result[0] !== 0;
      if (name === 'parse_record') return Object.freeze({
        present: result[0], form: result[1], count: result[2],
        tmin: result[3], tmax: result[4],
        coefficients: Object.freeze(Array.from(result.subarray(5))),
      });
      return result[0];
    };
    /**
     * Propagate uncertainty through a function by its module name (for example 'antoine_pressure').
     * @param {string} name @param {readonly unknown[]} values
     * @param {readonly (readonly number[])[]} [correlation] N by N matrix; omitted means independent
     */
    const propagate = (name, values, correlation) => {
      const number = numbers.get(name);
      if (number === undefined || !UNCERTAIN_NAMES.has(name)) return badCall(`unknown function: ${name}`);
      const names = (MEMBERS.find((m) => m[1] === name) ?? ['', '', ''])[2].split(' ');
      const isRecord = name === 'record_eval';
      const inputs = isRecord ? ['t'] : names;
      const given = isRecord ? values.slice(1) : values;
      if (values.length !== names.length) return badCall('argument count');
      const pairs = given.map((v, i) => measuredOf(v, inputs[i] ?? ''));
      const prefix = isRecord ? (() => {
        const r = /** @type {RecordResult} */ (values[0]);
        return [r.present, r.form, r.count, r.tmin, r.tmax, ...r.coefficients];
      })() : [];
      const args = [...prefix, ...pairs.map((p) => p[0]), ...pairs.map((p) => p[1])];
      if (correlation !== undefined) {
        if (correlation.length !== pairs.length) return badCall('correlation size');
        for (const row of correlation) {
          if (row.length !== pairs.length) return badCall('correlation size');
          args.push(...row);
        }
      }
      const pointer = abi('args', args.length);
      if (!pointer) return badCall('argument buffer');
      new Float64Array(memory.buffer, pointer, args.length).set(args);
      const status = abi(single ? 'propagate_f32' : 'propagate', number);
      if (status !== STATUS.OK) {
        const detail = abi('error_ptr');
        throw new ChemPropsError(status, text(abi('status_name', status)),
          text(detail + 48), text(detail + 80));
      }
      const out = new Float64Array(memory.buffer, abi('result_ptr'), abi('result_len'));
      const warnAt = out[2] ?? 0;
      const warnInput = warnAt > 0 ? (inputs[warnAt - 1] ?? '') : '';
      const result = Object.freeze({
        value: out[0], stdDev: out[1], gradient: Object.freeze(Array.from(out.subarray(3))),
        warnings: Object.freeze(warnAt > 0 ? ['near_limit'] : []),
        nearLimitInputs: Object.freeze(warnAt > 0 ? [warnInput] : []),
      });
      if (warnAt > 0) {
        console.warn(`near_limit: the two-standard-deviation interval of input ${warnInput} of ${name} leaves its range`);
      }
      return result;
    };
    /** @type {Record<string, Function>} */
    const functions = { call };
    // Not enumerable: the members of the plain table stay the keys of the object.
    Object.defineProperty(functions, 'propagate', { value: propagate });
    for (const [member, name, arguments_] of MEMBERS) {
      /** @param {...(number | string | readonly number[] | RecordResult)} values */
      functions[member] = (...values) => {
        if (values.length !== arguments_.split(' ').length) return badCall('argument count');
        if (name === 'is_inchikey' || name === 'parse_record') {
          const value = values[0];
          if (typeof value !== 'string') return badCall('expected string');
          return call(name, name === 'parse_record' ? Array.from(new TextEncoder().encode(value))
            : Array.from(value, (c) => c.charCodeAt(0)));
        }
        if (name === 'record_eval' && typeof values[1] !== 'number') return propagate(name, values);
        if (name === 'record_eval') {
          const record = /** @type {RecordResult} */ (values[0]);
          return call(name, [record.present, record.form, record.count, record.tmin,
            record.tmax, ...record.coefficients, /** @type {number} */ (values[1])]);
        }
        if (UNCERTAIN_NAMES.has(name)
          && values.slice(name === 'record_eval' ? 1 : 0).some((v) => typeof v !== 'number')) {
          return propagate(name, values);
        }
        const flat = /** @type {number[]} */ (values.flat());
        if (name === 'group_sum' || name.startsWith('kay_')) flat.unshift(/** @type {readonly number[]} */ (values[0]).length);
        return call(name, flat);
      };
    }
    return /** @type {Functions} */ (/** @type {unknown} */ (functions));
  };
  const f64 = precision(false), f32 = precision(true);
  installNumberForms(/** @type {Record<string, Function>} */ (/** @type {unknown} */ (f64)),
    /** @type {Record<string, Function>} */ (/** @type {unknown} */ (f32)), (input, reason) => {
    throw new ChemPropsError(STATUS.INVALID_INPUT, 'invalid_input', input, reason);
  });
  return Object.freeze({ version: text(abi('version')), exports, functionNames,
    f64: Object.freeze(f64), f32: Object.freeze(f32) });
}
