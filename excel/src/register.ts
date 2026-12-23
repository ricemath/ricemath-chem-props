import { load } from "../../wasm/js/chem-props.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  IS_INCHIKEY: functions.is_inchikey,
  CG_TC: functions.cg_tc,
  CG_PC: functions.cg_pc,
  CG_VC: functions.cg_vc,
  CG_TB: functions.cg_tb,
  CG_TM: functions.cg_tm,
  CG_OMEGA: functions.cg_omega,
  RACKETT_VOLUME: functions.rackett_volume,
  RACKETT_VOLUME_REF: functions.rackett_volume_ref,
  COSTALD_VOLUME: functions.costald_volume,
  DIPPR_100: functions.dippr_100,
  DIPPR_101: functions.dippr_101,
  DIPPR_102: functions.dippr_102,
  DIPPR_104: functions.dippr_104,
  DIPPR_105: functions.dippr_105,
  DIPPR_106: functions.dippr_106,
  DIPPR_107: functions.dippr_107,
  GROUP_SUM: functions.group_sum,
  JOBACK_TB: functions.joback_tb,
  JOBACK_TM: functions.joback_tm,
  JOBACK_TC: functions.joback_tc,
  JOBACK_PC: functions.joback_pc,
  JOBACK_VC: functions.joback_vc,
  JOBACK_HF: functions.joback_hf,
  JOBACK_GF: functions.joback_gf,
  JOBACK_HVAP: functions.joback_hvap,
  JOBACK_HFUS: functions.joback_hfus,
  JOBACK_CP: functions.joback_cp,
  JOBACK_VISCOSITY: functions.joback_viscosity,
  LYDERSEN_TC: functions.lydersen_tc,
  LYDERSEN_PC: functions.lydersen_pc,
  LYDERSEN_VC: functions.lydersen_vc,
  NASA7_CP_R: functions.nasa7_cp_r,
  NASA7_H_RT: functions.nasa7_h_rt,
  NASA7_S_R: functions.nasa7_s_r,
  NASA9_CP_R: functions.nasa9_cp_r,
  NASA9_H_RT: functions.nasa9_h_rt,
  NASA9_S_R: functions.nasa9_s_r,
  SHOMATE_CP: functions.shomate_cp,
  SHOMATE_ENTHALPY: functions.shomate_enthalpy,
  SHOMATE_ENTROPY: functions.shomate_entropy,
  LETSOU_STIEL_VISCOSITY: functions.letsou_stiel_viscosity,
  CHAPMAN_ENSKOG_VISCOSITY: functions.chapman_enskog_viscosity,
  SATO_RIEDEL_CONDUCTIVITY: functions.sato_riedel_conductivity,
  EUCKEN_CONDUCTIVITY: functions.eucken_conductivity,
  EUCKEN_MODIFIED_CONDUCTIVITY: functions.eucken_modified_conductivity,
  ANTOINE_PRESSURE: functions.antoine_pressure,
  ANTOINE_TEMPERATURE: functions.antoine_temperature,
  WAGNER_PRESSURE: functions.wagner_pressure,
  WAGNER36_PRESSURE: functions.wagner36_pressure,
  LEE_KESLER_PRESSURE: functions.lee_kesler_pressure,
  AMBROSE_WALTON_PRESSURE: functions.ambrose_walton_pressure,
  ACENTRIC_FACTOR: functions.acentric_factor,
  LEE_KESLER_ACENTRIC: functions.lee_kesler_acentric,
  WATSON_ENTHALPY: functions.watson_enthalpy,
  PITZER_ENTHALPY: functions.pitzer_enthalpy,
  RIEDEL_ENTHALPY: functions.riedel_enthalpy,
  CHEN_ENTHALPY: functions.chen_enthalpy,
  PARSE_RECORD: functions.parse_record,
  RECORD_EVAL: functions.record_eval,
  WAGNER_TEMPERATURE: functions.wagner_temperature,
  WAGNER36_TEMPERATURE: functions.wagner36_temperature,
  DIPPR_100_TEMPERATURE: functions.dippr_100_temperature,
  DIPPR_101_TEMPERATURE: functions.dippr_101_temperature,
  DIPPR_102_TEMPERATURE: functions.dippr_102_temperature,
  DIPPR_104_TEMPERATURE: functions.dippr_104_temperature,
  DIPPR_105_TEMPERATURE: functions.dippr_105_temperature,
  DIPPR_106_TEMPERATURE: functions.dippr_106_temperature,
  DIPPR_107_TEMPERATURE: functions.dippr_107_temperature,
  KAY_TC: functions.kay_tc,
  KAY_PC: functions.kay_pc,
  KAY_OMEGA: functions.kay_omega,
  LORENTZ_SIGMA: functions.lorentz_sigma,
  BERTHELOT_EPSILON: functions.berthelot_epsilon,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_chem_props_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm request failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = CustomFunctions.ErrorCode;
  setErrorFactory(
    (code, message): Error =>
      new CustomFunctions.Error(
        code === "#NUM!"
          ? codes.invalidNumber
          : code === "#N/A"
            ? codes.notAvailable
            : codes.invalidValue,
        message,
      ),
  );
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
