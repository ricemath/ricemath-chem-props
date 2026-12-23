import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/chem-props.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
const wasm = process.env.RICEMATH_CHEM_PROPS_WASM;
assert.ok(wasm);
const module = await load(readFileSync(wasm));
setEngine(module);
const record = "invented;;;cp;dippr100;200;600;1 2 3 4 5";
function specialArgs(name: string, t: number): unknown[] | undefined {
  const a = [3, 0.001, 0, 0, 0, 1, 2];
  if (name.startsWith("nasa")) return [[name.startsWith("nasa7") ? a : [0, 0, ...a]], t];
  if (name.startsWith("shomate")) return [[[3, 1, 2, 0, 0, 0, 0, 0]], t];
  if (name === "parse_record") return [t === 300 ? record : " # absent"];
  if (name === "record_eval") return [[Object.values(module.f64.parseRecord(record)).flat()], t];
  return undefined;
}
await test("Given two valid inputs per member, when Excel calls part 3, then wrapper bits match", (): void => {
  for (const name of module.functionNames.slice(
    32,
    module.functionNames.indexOf("wagner_temperature"),
  )) {
    const fn = Object.entries(functions).find(([key]): boolean => key === name)?.[1];
    assert.ok(fn, name);
    for (const t of [300, 400]) {
      let args: unknown[] = [640, 3.2e6, 0.2, t];
      if (name === "letsou_stiel_viscosity") args = [640, 3.2e6, 0.2, 44, t];
      if (name === "chapman_enskog_viscosity") args = [44, 3.5, 200, t];
      if (name === "sato_riedel_conductivity") args = [640, 280, 44, t];
      if (name.startsWith("eucken")) args = [44, t, 1e-5];
      if (name.startsWith("antoine")) args = [8, 1500, -40, t];
      if (name.startsWith("wagner")) args = [[[-7, 1, -2, -3]], 640, 3.2e6, t];
      if (name === "acentric_factor") args = [3.2e6, t];
      if (name === "lee_kesler_acentric" || name === "riedel_enthalpy" || name === "chen_enthalpy")
        args = [640, 3.2e6, t];
      if (name === "watson_enthalpy") args = [640, 280, 30000, 0.38, t];
      if (name === "pitzer_enthalpy") args = [640, 0.2, t];
      args = specialArgs(name, t) ?? args;
      const nativeArgs = args.map((arg): unknown => (Array.isArray(arg) ? arg.flat() : arg));
      if (name === "record_eval") nativeArgs[0] = module.f64.parseRecord(record);
      const member = name.replace(/_([a-z0-9])/g, (_, c: string): string => c.toUpperCase());
      const native: unknown = Object.entries(module.f64).find(
        ([key]): boolean => key.toLowerCase() === member.toLowerCase(),
      )?.[1];
      assert.ok(typeof native === "function", name);
      const expected: unknown = Reflect.apply(native, undefined, nativeArgs);
      assert.deepEqual(
        Reflect.apply(fn, undefined, args),
        name === "parse_record" ? [Object.values(expected as object).flat()] : expected,
        name,
      );
    }
  }
});
await test("Given invalid input in each module, when called, then Excel errors retain details", (): void => {
  for (const [name, args, error] of [
    ["nasa7_cp_r", [[[1]], 300], /#VALUE!/],
    ["eucken_conductivity", [0, 1, 1], /#NUM!.*mw/],
    ["antoine_pressure", [8, 1500, -40, 0], /#NUM!.*t/],
    ["parse_record", ["invalid"], /#NUM!.*fields/],
    ["record_eval", [[[1, 0.5, 3, 200, 600, 8, 1500, -40, 0, 0, 0, 0, 0]], 300], /#VALUE!.*record/],
    ["lee_kesler_pressure", [640, 3.2e6, 0.2, 641], /#NUM!.*t/],
    ["watson_enthalpy", [640, 640, 30000, 0.38, 300], /#NUM!.*t_ref/],
  ] as const) {
    const fn = Object.entries(functions).find(([key]): boolean => key === name)?.[1];
    assert.ok(fn, name);
    assert.throws(() => Reflect.apply(fn, undefined, args), error);
  }
});
