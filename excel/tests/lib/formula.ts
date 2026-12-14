import { readFile } from "node:fs/promises";
import { load } from "../../../wasm/js/chem-props.js";
import { setEngine } from "../../src/engine.ts";
import * as functions from "../../src/functions.ts";

type Argument = number | string | number[][];

/** Split a formula argument list at the commas that are outside braces and quotes. */
function splitArguments(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let quoted = false;
  let current = "";
  for (const ch of text) {
    if (ch === '"') quoted = !quoted;
    if (!quoted && ch === "{") depth++;
    if (!quoted && ch === "}") depth--;
    if (!quoted && depth === 0 && ch === ",") {
      parts.push(current.trim());
      current = "";
    } else current += ch;
  }
  if (current.trim() !== "") parts.push(current.trim());
  return parts;
}

/** Read one argument: a number, a quoted text, or a row of numbers in braces. */
function parseArgument(text: string): Argument {
  if (text.startsWith('"')) return text.slice(1, -1);
  if (text.startsWith("{")) return [text.slice(1, -1).split(",").map(Number)];
  return Number(text);
}

/** Load the wasm module that the functions use. */
export async function loadEngine(modulePath: string): Promise<void> {
  setEngine(await load(await readFile(modulePath)));
}

/** Evaluate one `=CHEMPROPS.NAME(args)` formula and return the text of the cell value. */
export function evaluateFormula(formula: string): string {
  const match = /^=CHEMPROPS\.([A-Z0-9_]+)\((.*)\)$/.exec(formula.trim());
  if (!match?.[1]) throw new Error(`Not a CHEMPROPS formula: ${formula}`);
  const name = match[1].toLowerCase();
  const target = (functions as Record<string, unknown>)[name];
  if (typeof target !== "function") throw new Error(`No function ${name}`);
  try {
    const value = (target as (...a: Argument[]) => unknown)(
      ...splitArguments(match[2] ?? "").map(parseArgument),
    );
    if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
    if (typeof value === "number") return value.toPrecision(12);
    return (value as number[][])
      .map((row) => row.map((v) => v.toPrecision(12)).join(" | "))
      .join("\n");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    return error.message;
  }
}
