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
const source = readFileSync("excel/src/functions.ts", "utf8");
function coverage(names: string[]): void {
  for (const member of Object.keys(module.f64).filter((key): boolean => key !== "call")) {
    // Excel number forms have their own task: worksheet cells cannot hold bigint ratios,
    // and these explicit F32 methods have no custom function in the present worksheet API.
    if (member.endsWith("F32") || member.endsWith("Ratio")) continue;
    const name = names.find(
      (key): boolean => key.replaceAll("_", "").toLowerCase() === member.toLowerCase(),
    );
    assert.ok(name, `Missing custom function for ${member}`);
    assert.equal(
      [...source.matchAll(new RegExp(`@customfunction ${name.toUpperCase()}\\b`, "g"))].length,
      1,
      member,
    );
  }
}
await test("Given wrapper members, when coverage is checked, then each has one custom function", (): void => {
  coverage(Object.keys(functions));
  for (const name of module.functionNames) {
    assert.throws(
      () => {
        coverage(Object.keys(functions).filter((key): boolean => key !== name));
      },
      new RegExp(name.replaceAll("_", ""), "i"),
    );
  }
});
await test("Given fixture tables, when read, then every row is retained", (): void => {
  const tables = ["cases", "records", "values", "values_f32"];
  assert.deepEqual(
    tables.map((name): number => fixture(name).length),
    [1324, 28, 1114, 1114],
  );
  assert.equal(rows.length, fixture("values").length);
  assert.deepEqual(numbers("-"), []);
});
/** Restore worksheet range arguments from the native flat ABI. */
function argumentsFor(name: string, args: number[]): (number | string | number[][])[] {
  if (name === "parse_record") return [new TextDecoder().decode(Uint8Array.from(args))];
  if (name === "record_eval") return [[args.slice(0, 13)], ...args.slice(13)];
  if (name.endsWith("_temperature") && name !== "antoine_temperature") {
    const n = /^(wagner|dippr_10[25]_)/.test(name) ? 4 : 5;
    const k = name.startsWith("wagner") ? 4 : n;
    return [[args.slice(0, k)], ...args.slice(k)];
  }
  if (name.startsWith("kay_")) {
    const [count] = args;
    assert.ok(count !== undefined);
    return [[args.slice(1, 1 + count)], [args.slice(1 + count)]];
  }
  const counts: Record<string, number> = { nasa7: 7, nasa9: 9, shomate: 8, wagner: 4, wagner36: 4 };
  const count = counts[name.split("_")[0] ?? ""] ?? 0;
  if (count) return [[args.slice(0, count)], ...args.slice(count)];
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

  for (const row of rows) {
    const [, , id, caseId, input, output, status, detail] = row;
    assert.ok(id && caseId && input && output && status && detail);
    const name = module.functionNames[Number(id)];
    assert.ok(name);
    const fn = Object.entries(functions).find(([key]): boolean => key === name)?.[1];
    assert.ok(fn, `Missing custom function for ${name}`);
    const invoke = (): unknown => Reflect.apply(fn, undefined, argumentsFor(name, numbers(input)));
    const label = `${name} case ${caseId}`;
    if (Number(status) === 0) {
      const actual = invoke() as number | boolean | number[][];
      const values = [actual].flat(2).map(Number);
      const expected = output.split(",");
      assert.equal(values.length, expected.length, label);
      const view = new DataView(new ArrayBuffer(8));
      for (const [i, value] of values.entries()) {
        view.setFloat64(0, value);
        assert.equal(view.getBigUint64(0).toString(16).padStart(16, "0"), expected[i], label);
      }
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
  assert.equal(replayed, rows.length);
  context.diagnostic(`Replayed ${String(replayed)} f64 R lines`);
});
await test("Given worksheet ranges, when flattened, then row order and shape checks hold", (): void => {
  const counts = [[1, 2], [3]],
    values = [[4], [5, 6]];
  assert.equal(
    functions.group_sum(counts, values),
    functions.group_sum([counts.flat()], [values.flat()]),
  );
  assert.equal(functions.group_sum([], []), 0);
  assert.throws(() => functions.group_sum([[1]], []), /#NUM!.*values/);
  assert.throws(() => functions.dippr_100([[1]], 300), /#VALUE!/);
});

/** Read generated expansion references in place without changing their values. */
function referenceRows(file: string): string[][] {
  return readFileSync(`tests/data/${file}.tsv`, "utf8")
    .trim()
    .split("\n")
    .filter((line) => !line.startsWith("#"))
    .map((line) => line.split("\t"));
}
await test("Given inverse and mixture references, when every added Excel function runs, then values and invalid inputs agree", (): void => {
  const seen = new Set<string>();
  for (const [name, params, t, y, lo, hi] of referenceRows("inverse")) {
    assert.ok(name && params && t && y && lo && hi);
    const p = params.split(" ").map(Number);
    const n = name.startsWith("wagner") || /10[25]_/.test(name) ? 4 : 5;
    const args = [[p.slice(0, n)], ...p.slice(n), Number(y), Number(lo), Number(hi)];
    const fn = Object.entries(functions).find(([key]) => key === name)?.[1];
    assert.ok(fn, name);
    const actual: unknown = Reflect.apply(fn, undefined, args);
    assert.ok(typeof actual === "number");
    assert.ok(Math.abs(actual - Number(t)) <= 1e-8 * Number(t), name);
    assert.throws(
      () => Reflect.apply(fn, undefined, [...args.slice(0, -1), 0]),
      /#NUM!.*invalid_input/,
    );
    seen.add(name);
  }
  for (const [name, a, b, c, expected] of referenceRows("mixture")) {
    assert.ok(name && a && b && c && expected);
    const args = name.startsWith("kay_")
      ? [[a.split(" ").map(Number)], [b.split(" ").map(Number)]]
      : [Number(a), Number(b), ...(c === "-" ? [] : [Number(c)])];
    const fn = Object.entries(functions).find(([key]) => key === name)?.[1];
    assert.ok(fn, name);
    const actual: unknown = Reflect.apply(fn, undefined, args);
    assert.ok(typeof actual === "number");
    assert.ok(
      Math.abs(actual - Number(expected)) <=
        4 * Number.EPSILON * Math.max(Math.abs(Number(expected)), 1e-300),
      name,
    );
    assert.throws(
      () => Reflect.apply(fn, undefined, [name.startsWith("kay_") ? [] : -1, ...args.slice(1)]),
      /#NUM!.*invalid_input/,
    );
    seen.add(name);
  }
  assert.equal(seen.size, 14);
});
