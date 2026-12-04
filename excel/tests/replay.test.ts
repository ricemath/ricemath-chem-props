import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/chem-props.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fixture, numbers, results } from "./lib/fixtures.ts";

const rows = results();
const wasm = process.env.RICEMATH_CHEM_PROPS_WASM;
assert.ok(wasm, "RICEMATH_CHEM_PROPS_WASM must name the wasm module");
const module = await load(readFileSync(wasm));
setEngine(module);

await test("Given wasm, when this row loads, then all 28 new custom functions exist", (): void => {
  for (const name of module.functionNames.slice(4, 32))
    assert.ok(Object.hasOwn(functions, name), name);
});

await test("Given fixture tables, when read, then every row is retained", (): void => {
  for (const [name, count] of [
    ["cases", 1324],
    ["records", 28],
    ["values", 1114],
    ["values_f32", 1114],
  ] as const) {
    assert.equal(fixture(name).length, count, name);
  }
  assert.equal(rows.length, fixture("values").length);
  assert.deepEqual(numbers("-"), []);
});

/** Restore worksheet range arguments from the native flat ABI. */
function argumentsFor(name: string, args: number[]): (number | number[][])[] {
  if (name === "group_sum") {
    const [count] = args;
    assert.ok(count !== undefined);
    return [[args.slice(1, 1 + count)], [args.slice(1 + count)]];
  }
  if (name.startsWith("dippr_") || name === "joback_cp") {
    const count = name === "dippr_102" || name === "dippr_105" || name === "joback_cp" ? 4 : 5;
    return [[args.slice(0, count)], ...args.slice(count)];
  }
  if (name === "joback_viscosity") {
    const [mw] = args;
    assert.ok(mw !== undefined);
    return [mw, [args.slice(1, 3)], ...args.slice(3)];
  }
  return args;
}

await test("Given native results, when bound functions replay, then bits and Excel errors match", (context): void => {
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const row of rows) {
    const [, , id, caseId, input, output, status, detail] = row;
    assert.ok(id && caseId && input && output && status && detail);
    const name = module.functionNames[Number(id)];
    assert.ok(name);
    const fn = Object.entries(functions).find(([key]): boolean => key === name)?.[1];
    if (!fn) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const invoke = (): unknown => Reflect.apply(fn, undefined, argumentsFor(name, numbers(input)));
    const label = `${name} case ${caseId}`;
    if (Number(status) === 0) {
      const actual = invoke();
      assert.equal(typeof actual, "number", label);
      const view = new DataView(new ArrayBuffer(8));
      view.setFloat64(0, Number(actual));
      assert.equal(view.getBigUint64(0).toString(16).padStart(16, "0"), output, label);
    } else {
      const kind = Number(status) & 255;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(code) &&
          (detail === "-" || error.message.includes(detail)),
        label,
      );
    }
    replayed++;
  }
  assert.ok(replayed > 0);
  context.diagnostic(
    `Replayed ${replayed} f64 R lines; unbound ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});

await test("Given worksheet ranges, when flattened, then row order and shape checks hold", (): void => {
  assert.equal(
    functions.group_sum([[1, 2], [3]], [[4], [5, 6]]),
    functions.group_sum([[1, 2, 3]], [[4, 5, 6]]),
  );
  assert.equal(functions.group_sum([], []), 0);
  assert.equal(
    functions.joback_cp(
      [
        [1, 2],
        [3, 4],
      ],
      300,
    ),
    functions.joback_cp([[1, 2, 3, 4]], 300),
  );
  assert.throws(() => functions.group_sum([[1]], []), /#NUM!.*values/);
  assert.throws(() => functions.dippr_100([[1]], 300), /#VALUE!/);
});
