import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import path from "node:path";
import { load } from "../../wasm/js/chem-props.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

/** Print formula results using invented caller inputs, without an Excel host. */
export async function runExample(modulePath: string): Promise<string> {
  setEngine(await load(await readFile(modulePath)));
  const rows: [string, () => number][] = [
    [
      "=CHEMPROPS.ANTOINE_PRESSURE(8,1500,-40,300)",
      (): number => functions.antoine_pressure(8, 1500, -40, 300),
    ],
    ["=CHEMPROPS.JOBACK_TB(100)", (): number => functions.joback_tb(100)],
    [
      "=CHEMPROPS.RACKETT_VOLUME(500,5000000,0.25,300)",
      (): number => functions.rackett_volume(500, 5000000, 0.25, 300),
    ],
    [
      "=CHEMPROPS.DIPPR_100({1,2,3,4,5},2)",
      (): number => functions.dippr_100([[1, 2, 3, 4, 5]], 2),
    ],
    [
      "=CHEMPROPS.PITZER_ENTHALPY(500,0.2,300)",
      (): number => functions.pitzer_enthalpy(500, 0.2, 300),
    ],
    ["=CHEMPROPS.CG_TC(0)", (): number => functions.cg_tc(0)],
    ["=CHEMPROPS.DIPPR_100({1,2},300)", (): number => functions.dippr_100([[1, 2]], 300)],
  ];
  return (
    "Formula | Cell value (12 significant digits) or error: hover message\n" +
    rows
      .map(([formula, evaluate]): string => {
        try {
          return `${formula} | ${evaluate().toPrecision(12)}`;
        } catch (error: unknown) {
          if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
          return `${formula} | ${error.message}`;
        }
      })
      .join("\n") +
    "\n"
  );
}

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const modulePath = process.argv[2];
  if (!modulePath) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  process.stdout.write(await runExample(modulePath));
}
