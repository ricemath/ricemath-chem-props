import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";

const root = path.resolve(import.meta.dirname, "../..");
function sandbox(): string {
  const dir = mkdtempSync(path.join(tmpdir(), "chemprops-addin-"));
  cpSync(path.join(root, "excel"), path.join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [path.join(dir, "excel/tools/addin.mjs"), ...args], {
    encoding: "utf8",
  });
}
await test("Given JSDoc, when checked, then metadata has 60 ids and the registration map matches", (): void => {
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const metadata = JSON.parse(
    readFileSync(path.join(root, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const register = readFileSync(path.join(root, "excel/src/register.ts"), "utf8");
  const ids = Array.from(
    register.matchAll(/^  ([A-Z0-9_]+): functions\./gm),
    (m): string => m[1] ?? "",
  );
  assert.equal(metadata.functions.length, 60);
  assert.deepEqual(ids.sort(), metadata.functions.map((f): string => f.id).sort());
});
await test("Given changed or missing documentation, when checked, then failure names the function", (): void => {
  const dir = sandbox();
  const file = path.join(dir, "excel/src/functions.ts");
  const original = readFileSync(file, "utf8");
  for (const replacement of ["@param key Changed text.", "@param key"]) {
    writeFileSync(file, original.replace(/@param key[^\n]*/, replacement));
    const result = run(dir, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /IS_INCHIKEY/);
    assert.equal(
      readFileSync(path.join(dir, "excel/generated/functions.json"), "utf8"),
      readFileSync(path.join(root, "excel/generated/functions.json"), "utf8"),
    );
  }
  writeFileSync(
    file,
    original.replace("Check the syntax of an InChIKey without checking its check digit.", ""),
  );
  assert.match(String(run(dir, "functions-json").stderr), /IS_INCHIKEY.*description/);
});
await test("Given a manifest, when checked, then namespace, resources, version and XML are validated", (): void => {
  const dir = sandbox();
  const file = path.join(dir, "excel/manifest.xml");
  const original = readFileSync(file, "utf8");
  assert.equal(run(dir, "check-manifest").status, 0);
  for (const [from, to] of [
    ["CHEMPROPS", "WRONG"],
    ["functions.html", "missing.html"],
    ["0.1.0.0", "0.2.0.0"],
    ["</OfficeApp>", "</Broken>"],
  ]) {
    assert.ok(from !== undefined && to !== undefined);
    writeFileSync(file, original.replace(from, to));
    assert.notEqual(run(dir, "check-manifest").status, 0, to);
  }
});
