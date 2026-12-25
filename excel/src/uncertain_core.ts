import { ChemPropsError, STATUS } from "../../wasm/js/chem-props.js";
import type { Measurable, RecordResult } from "../../wasm/js/chem-props.js";
import { call, engine } from "./engine.ts";

/** One result row: value, std_dev, note. The note is empty or the near_limit warning text. */
export type UncertainRow = (number | string)[][];

/** Read a standard deviation cell: an empty cell counts as 0. */
function deviation(cell: unknown): number {
  if (cell === undefined || cell === null || cell === "") return 0;
  if (typeof cell !== "number") {
    throw new ChemPropsError(
      STATUS.INVALID_INPUT,
      "invalid_input",
      "std_dev",
      "std_dev must be a number",
    );
  }
  return cell;
}

/** Read the 13 cells of a PARSE_RECORD row. */
function recordOf(cells: number[][]): RecordResult {
  const [present = NaN, form = NaN, count = NaN, tmin = NaN, tmax = NaN, ...coefficients] =
    cells.flat();
  if (
    !Number.isInteger(form) ||
    form < 0 ||
    form > 11 ||
    !Number.isInteger(count) ||
    count < 0 ||
    count > 8
  ) {
    throw new ChemPropsError(STATUS.BAD_CALL, "bad_call", "record", "invalid form or count");
  }
  return { present, form, count, tmin, tmax, coefficients };
}

/**
 * Propagate standard deviations through one plain function and shape the row.
 * `values` are the inputs in the plain order; `sds` hold one standard deviation for each
 * input (for record_eval: the temperature only, `skip` = 1 leading record input).
 */
export function propagateRow(
  name: string,
  values: readonly (number | number[][])[],
  sds: readonly unknown[],
  skip: number,
): UncertainRow {
  return call((): UncertainRow => {
    const given: (Measurable | RecordResult)[] = values.map((v, i): Measurable | RecordResult => {
      if (i < skip) return recordOf(v as number[][]);
      return { value: v as number, stdDev: deviation(sds[i - skip]) };
    });
    const result = engine().f64.propagate(name, given);
    const note = result.warnings.includes("near_limit")
      ? `near_limit: the two-standard-deviation interval of input ${result.nearLimitInputs[0] ?? ""} leaves its range`
      : "";
    return [[result.value, result.stdDev, note]];
  });
}
