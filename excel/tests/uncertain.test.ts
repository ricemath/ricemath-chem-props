import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/chem-props.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as uncertain from "../src/uncertain.ts";

const wasm = process.env.RICEMATH_CHEM_PROPS_WASM;
assert.ok(wasm, "RICEMATH_CHEM_PROPS_WASM must name the wasm module");
setEngine(await load(readFileSync(wasm)));

type Row = (number | string)[][];
const plain = functions as unknown as Record<string, (...a: unknown[]) => unknown>;
const underlined = uncertain as unknown as Record<string, (...a: unknown[]) => Row>;

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  const lines = readFileSync("tests/data/uncertain_reference.tsv", "utf8")
    .split("\n")
    .filter((l): boolean => l !== "" && !l.startsWith("#"));
  let checked = 0;
  for (const line of lines) {
    const cells = line.split("\t");
    const name = cells[0] ?? "";
    if (!name.endsWith("_u")) continue;
    const base = name.slice(0, -2);
    const n = Number(cells[1]);
    const x = cells.slice(2, 2 + n).map(Number);
    const value = Number(cells[2 + n]);
    const gradient = cells.slice(3 + n, 3 + 2 * n).map(Number);
    const sds = x.map((v): number => Math.abs(v) * 1e-4);
    const fn = underlined[`${base}_u`];
    if (!fn) continue;
    const row = fn(...x, ...sds)[0];
    assert.ok(row, base);
    const expected = Math.sqrt(
      gradient.reduce((sum, g, i): number => sum + (g * (sds[i] ?? 0)) ** 2, 0),
    );
    assert.ok(Math.abs(Number(row[0]) - value) <= 1e-12 * Math.abs(value), `${base} value`);
    assert.ok(Math.abs(Number(row[1]) - expected) <= 1e-9 * expected, `${base} std_dev`);
    assert.equal(row.length, 3, base);
    checked += 1;
  }
  assert.ok(checked >= 60, `only ${String(checked)} reference rows`);
});

await test("Given zero or empty std_dev, when called, then value equals the plain bits and std_dev is 0", (): void => {
  for (const sd of [0, "", undefined]) {
    const row = uncertain.cg_tc_u(2, sd as number)[0];
    assert.ok(row);
    assert.ok(Object.is(row[0], functions.cg_tc(2)));
    assert.equal(row[1], 0);
    assert.equal(row[2], "");
  }
  const row = uncertain.joback_tb_u(100, 0)[0];
  assert.ok(row);
  assert.ok(Object.is(row[0], functions.joback_tb(100)));
});

await test("Given a bad std_dev, when called, then the error names std_dev", (): void => {
  for (const sd of [-1, NaN, Infinity]) {
    assert.throws(() => uncertain.cg_tc_u(2, sd), /std_dev/);
  }
  assert.throws(() => uncertain.cg_tc_u(2, "x" as unknown as number), /std_dev/);
});

await test("Given a nominal value outside its range, when called, then the error is the plain error", (): void => {
  assert.throws(() => uncertain.cg_tc_u(-1, 0.1), /#NUM!.*sum/);
});

await test("Given a wide interval, when called, then the note carries near_limit and the result is whole", (): void => {
  const row = uncertain.cg_tc_u(2, 0.9)[0];
  assert.ok(row);
  assert.match(String(row[2]), /^near_limit: .*sum/);
  assert.ok(Number(row[1]) > 0);
});

await test("Given the plain functions, when listed, then each keeps its plain call", (): void => {
  assert.equal(typeof plain["cg_tc"], "function");
  assert.equal(functions.cg_tc.length, 1);
  assert.equal(uncertain.cg_tc_u.length, 2);
});
