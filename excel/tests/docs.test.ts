import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";

import { runExample } from "../examples/example.ts";

const root = path.resolve(import.meta.dirname, "../..");
const documentPath = path.join(root, "docs/excel.md");
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string, after = ""): string {
  const start = document.indexOf(after);
  assert.notEqual(start, -1, `Missing marker: ${after}`);
  const pattern = new RegExp("```" + language + "\\n([\\s\\S]*?)```");
  const match = pattern.exec(document.slice(start));
  assert.ok(match?.[1], `Missing ${language} block`);
  return match[1];
}

function equalLines(actual: string, expected: string): void {
  const lines = actual.split("\n");
  const expectedLines = expected.split("\n");
  for (let i = 0; i < Math.max(lines.length, expectedLines.length); i++) {
    assert.equal(lines[i], expectedLines[i], `Example output line ${String(i + 1)}`);
  }
}

await test("Given the document, when the example runs, then every output line matches", async (): Promise<void> => {
  const document = readFileSync(documentPath, "utf8");
  const wasm = process.env.RICEMATH_CHEM_PROPS_WASM;
  assert.ok(wasm, "RICEMATH_CHEM_PROPS_WASM must name the built module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", path.join(root, "excel/examples/example.ts"), wasm],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  assert.equal(await runExample(wasm), result.stdout);
  equalLines(result.stdout, block(document, "text", marker));
});

await test("Given a changed output line, when compared, then the failure names that line", (): void => {
  const document = readFileSync(documentPath, "utf8");
  const expected = block(document, "text", marker);
  const originalLine = expected.split("\n")[1];
  assert.ok(originalLine);
  const changedDocument = document.replace(originalLine, "changed output");
  assert.throws((): void => {
    equalLines(expected, block(changedDocument, "text", marker));
  }, /Example output line 2/);
});

await test("Given the document, when checked, then its source, sections and all function ids exist", (): void => {
  const document = readFileSync(documentPath, "utf8");
  assert.equal(
    block(document, "ts"),
    readFileSync(path.join(root, "excel/examples/example.ts"), "utf8"),
  );
  for (const section of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ])
    assert.ok(document.includes(`## ${section}\n`), section);
  assert.match(document, /owner steps/i);
  assert.doesNotMatch(document, /TODO/);
  const metadata = JSON.parse(
    readFileSync(path.join(root, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  for (const { id } of metadata.functions)
    assert.ok(document.includes(`\`CHEMPROPS.${id}\``), `Missing function ${id}`);
});
