import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { ChemPropsError, load, STATUS } from "../../wasm/js/chem-props.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { cg_pc, cg_tc, cg_vc, is_inchikey } from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization is required", (): void => {
  assert.throws(() => engine(), /engine/i);
});

const wasm = process.env.RICEMATH_CHEM_PROPS_WASM;
assert.ok(wasm, "RICEMATH_CHEM_PROPS_WASM must name the wasm module");
const module = await load(readFileSync(wasm));
setEngine(module);

await test("Given wasm, when custom functions run, then f64 results match exactly", (): void => {
  assert.equal(engine(), module);
  for (const key of ["AAAAAAAAAAAAAA-BBBBBBBBBB-C", "", "bad", "a".repeat(27)]) {
    assert.equal(is_inchikey(key), module.f64.isInchikey(key));
  }
  for (const sum of [1, 2, 10, 1e6]) {
    assert.ok(Object.is(cg_tc(sum), module.f64.cgTc(sum)));
    assert.ok(Object.is(cg_pc(sum), module.f64.cgPc(sum)));
    assert.ok(Object.is(cg_vc(sum), module.f64.cgVc(sum)));
  }
});

await test("Given invalid input, when dispatched, then NUM names the input", (): void => {
  for (const sum of [0, -1, NaN, Infinity]) {
    assert.throws(() => cg_tc(sum), /#NUM!.*sum/);
  }
});

await test("Given wrapper failures, when called, then Excel kinds and details survive", (): void => {
  for (const [status, code] of [
    [STATUS.INVALID_INPUT, "#NUM!"],
    [STATUS.NO_VALUE, "#NUM!"],
    [STATUS.NULL_POINTER, "#VALUE!"],
    [STATUS.PANIC, "#VALUE!"],
    [STATUS.UNKNOWN_ERROR, "#VALUE!"],
    [STATUS.BAD_CALL, "#VALUE!"],
    [257, "#NUM!"],
  ] as const) {
    assert.throws(
      () =>
        call((): never => {
          throw new ChemPropsError(status, "failure", "sum", "detail");
        }),
      new RegExp(`${code.replace(/[!]/g, "\\$&")}.*sum.*detail`),
    );
  }
  const original = new Error("original");
  assert.throws(
    () =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  setErrorFactory((code, message): Error => new TypeError(`${code}: ${message}`));
  assert.throws(() => cg_tc(0), TypeError);
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
});
