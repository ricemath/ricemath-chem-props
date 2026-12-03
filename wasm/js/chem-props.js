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
];
