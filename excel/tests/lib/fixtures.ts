import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

/** Read tab fields, omitting comments and the column header. */
export function fixture(name: string): string[][] {
  return readFileSync(`tests/fixtures/${name}.tsv`, "utf8")
    .split(/\r?\n/)
    .filter((line): boolean => line !== "" && !line.startsWith("#"))
    .slice(1)
    .map((line): string[] => line.split("\t"));
}

/** Decode optional native-result bits without interpreting the none marker as hex. */
export function numbers(field: string): number[] {
  if (field === "-") return [];
  return field.split(",").map((hex): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

/** Read all native R lines, retaining only the f64 calls for Excel. */
export function results(): string[][] {
  const path = process.env.RICEMATH_CHEM_PROPS_RESULTS;
  assert.ok(path, "RICEMATH_CHEM_PROPS_RESULTS must name the native results file");
  const lines = readFileSync(path, "utf8").trimEnd().split(/\r?\n/);
  const rows = lines.filter((line): boolean => line.startsWith("R\t"));
  assert.equal(lines.at(-1), `END ${String(rows.length)}`);
  return rows.map((line): string[] => line.split("\t")).filter((row): boolean => row[1] === "f64");
}
