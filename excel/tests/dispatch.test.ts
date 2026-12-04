import assert from "node:assert/strict";
import {
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmdirSync,
  unlinkSync,
  writeFileSync,
} from "node:fs";
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";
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

const gate = readFileSync("tools/gate.sh", "utf8");
const excelGate = gate.slice(gate.indexOf('JS_TOOLS="${RICEMATH_JS_TOOLS:'));

function excelSnapshot(): string[] {
  return readdirSync("excel", { recursive: true, withFileTypes: true })
    .filter((entry): boolean => entry.isFile())
    .map(
      (entry): string =>
        `${entry.name}:${readFileSync(join(entry.parentPath, entry.name), "utf8")}`,
    )
    .sort();
}

await test("Given missing tools, when Excel gate runs, then skips are explicit and files stay unchanged", (): void => {
  const before = excelSnapshot();
  const result = spawnSync("bash", ["-eu"], {
    input: `set -o pipefail
step() { :; }
have() { echo "SKIPPED: $1 is not installed"; return 1; }
have_wasm_target() { return 1; }
${excelGate}`,
    encoding: "utf8",
    timeout: 10000,
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const tool of ["tsc", "eslint", "prettier", "node"]) {
    assert.match(result.stdout, new RegExp(`SKIPPED: .*${tool}`));
  }
  assert.ok(result.stdout.endsWith("GATE GREEN\n"));
  assert.deepEqual(excelSnapshot(), before);
});

await test("Given malformed lint exceptions, when checked, then the gate names file and line", (): void => {
  const scanner = excelGate.split("<<'EXCEL_LINT'\n")[1]?.split("\nEXCEL_LINT")[0];
  assert.ok(scanner);
  const folder = mkdtempSync(join(tmpdir(), "chemprops-excel-"));
  const scanRoot = join(folder, "excel");
  mkdirSync(scanRoot);
  const file = join(scanRoot, "invalid.ts");
  const disable = ["// eslint", "disable-next-line"].join("-");
  try {
    for (const comment of [
      disable,
      `${disable} no-console`,
      `${disable} -- reason`,
      `${disable} -- -- reason`,
      `${disable} no-console -- `,
      `${disable} no-console -- intentional test case`,
    ]) {
      writeFileSync(file, comment);
      const result: import("node:child_process").SpawnSyncReturns<string> = spawnSync(
        "python3",
        ["-I", "-c", scanner],
        {
          cwd: folder,
          encoding: "utf8",
          input: "",
          timeout: 10000,
        },
      );
      const valid = comment.endsWith("intentional test case");
      assert.equal(result.status, valid ? 0 : 1, result.stderr);
      if (!valid) assert.match(result.stdout, /excel\/invalid.ts:1:/);
    }
  } finally {
    unlinkSync(file);
    rmdirSync(scanRoot);
    rmdirSync(folder);
  }
});
