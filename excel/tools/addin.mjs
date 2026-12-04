import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");
const read = (file) => readFileSync(path.join(root, file), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const metadataFile = "excel/generated/functions.json";
function shape(type) {
  const base = type.replace(/\[\]/g, "").trim();
  if (!["number", "string", "boolean"].includes(base)) fail(`Unsupported type: ${type}`);
  return { type: base, dimensionality: type.includes("[][]") ? "matrix" : "scalar" };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(path.join(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([^\s{]+)\s*\{/g,
    )) {
      const [, comment, member, signature, result] = match;
      const lines = comment.split("\n").map((line) => line.replace(/^\s*\*?\s?/, "").trim());
      const id = lines.find((line) => line.startsWith("@customfunction "))?.split(/\s+/)[1];
      if (!id) continue;
      const description = lines
        .slice(
          0,
          lines.findIndex((line) => line.startsWith("@")),
        )
        .join(" ")
        .trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = signature
        .split(",")
        .filter((p) => p.trim())
        .map((p) => {
          const [name, type] = p.trim().split(/:\s*/);
          const text = lines
            .find((line) => line.startsWith(`@param ${name} `))
            ?.slice(name.length + 8)
            .trim();
          if (!text) fail(`${id}: missing @param text for ${name}`);
          return { name, description: text, ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${member}: duplicate id ${id}`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return { functions };
}
function functionsJson(check) {
  const generated = JSON.stringify(metadata(), null, 2) + "\n";
  if (check) {
    const actual = read(metadataFile).split("\n");
    const expected = generated.split("\n");
    const line = expected.findIndex((text, i) => text !== actual[i]);
    if (line !== -1 || actual.length !== expected.length) {
      const at = line === -1 ? expected.length : line;
      const id = generated
        .slice(0, expected.slice(0, at + 1).join("\n").length)
        .match(/"id": "([^"]+)"/g)
        ?.at(-1);
      fail(`${id ?? "metadata"}: ${metadataFile} differs at line ${at + 1}`);
    }
  } else {
    mkdirSync(path.join(root, "excel/generated"), { recursive: true });
    writeFileSync(path.join(root, metadataFile), generated);
  }
}
// Parse the manifest's XML subset without a dependency; reject unsupported declarations.
function xml(source) {
  const stack = [],
    nodes = [];
  let cursor = 0,
    roots = 0;
  for (const match of source.matchAll(
    /<!--[\s\S]*?-->|<\?xml\s[^?]*\?>|<\/?[\w:]+(?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*\s*\/?>/g,
  )) {
    const between = source.slice(cursor, match.index);
    if (
      between.includes("<") ||
      /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(between) ||
      (!stack.length && between.trim())
    )
      fail("Malformed XML text");
    if (stack.length) stack.at(-1).text += between;
    cursor = match.index + match[0].length;
    const tag = match[0];
    if (tag.startsWith("<?") || tag.startsWith("<!--")) continue;
    const name = tag.match(/^<\/?([\w:]+)/)[1];
    if (tag.startsWith("</")) {
      if (tag !== `</${name}>` || stack.pop()?.name !== name) fail("Malformed XML closing tag");
    } else {
      if (!stack.length) roots++;
      const attrs = {};
      for (const attr of tag.matchAll(/([\w:.-]+)\s*=\s*(["'])(.*?)\2/g)) {
        if (Object.hasOwn(attrs, attr[1])) fail("Duplicate XML attribute");
        attrs[attr[1]] = attr[3];
      }
      const node = { name, attrs, text: "" };
      nodes.push(node);
      if (!tag.endsWith("/>")) stack.push(node);
    }
  }
  if (stack.length || roots !== 1 || source.slice(cursor).trim()) fail("Malformed XML document");
  return nodes;
}
function resources() {
  const files = new Map([
    ["excel/src/functions.html", "excel/src/functions.html"],
    ["excel/generated/functions.json", metadataFile],
    ["wasm/js/chem-props.js", "wasm/js/chem-props.js"],
  ]);
  for (const file of readdirSync(path.join(root, "excel/src")).filter((f) => f.endsWith(".ts")))
    files.set(`excel/src/${file.replace(/\.ts$/, ".js")}`, `excel/src/${file}`);
  return files;
}
function checkManifest() {
  const nodes = xml(read("excel/manifest.xml"));
  const text = (name) => nodes.find((n) => n.name === name)?.text.trim();
  if (!/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i.test(text("Id") ?? ""))
    fail("Invalid GUID Id");
  if (text("Version") !== JSON.parse(read("excel/package.json")).version + ".0")
    fail("Manifest Version mismatch");
  const namespace = nodes.find((n) => n.name === "Namespace")?.attrs.resid;
  if (
    !namespace ||
    !nodes.some(
      (n) =>
        n.name === "bt:String" && n.attrs.id === namespace && n.attrs.DefaultValue === "CHEMPROPS",
    )
  )
    fail("Namespace must be CHEMPROPS");
  const files = resources();
  const urls = nodes.filter(
    (n) => n.name === "bt:Url" || (n.name === "SourceLocation" && n.attrs.DefaultValue),
  );
  if (!urls.length) fail("Missing manifest resource URLs");
  for (const node of urls) {
    const url = new URL(node.attrs.DefaultValue);
    const file = files.get(url.pathname.slice(1));
    if (
      url.origin !== "https://localhost:3000" ||
      url.search ||
      url.hash ||
      !file ||
      !existsSync(path.join(root, file))
    )
      fail(`Missing build resource: ${url.href}`);
  }
  for (const node of nodes.filter((n) => n.attrs.resid && n.name !== "Namespace"))
    if (!nodes.some((n) => n.attrs.id === node.attrs.resid))
      fail(`Missing resource id: ${node.attrs.resid}`);
}
function build(out) {
  if (!out) fail("Usage: build <out>");
  functionsJson(true);
  checkManifest();
  const output = path.resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", path.join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", output],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0) fail("tsc build failed");
  const copy = (source, destination) => {
    const target = path.join(output, destination);
    mkdirSync(path.dirname(target), { recursive: true });
    copyFileSync(path.join(root, source), target);
  };
  for (const [destination, source] of resources())
    if (!source.endsWith(".ts")) copy(source, destination);
  copy("excel/manifest.xml", "manifest.xml");
  const wasm = "target/wasm/ricemath_chem_props_wasm.wasm";
  if (existsSync(path.join(root, wasm))) copy(wasm, "excel/src/ricemath_chem_props_wasm.wasm");
  else console.log("SKIPPED: wasm module is not built");
}
try {
  const [command, argument] = process.argv.slice(2);
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest") checkManifest();
  else if (command === "build") build(argument);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
