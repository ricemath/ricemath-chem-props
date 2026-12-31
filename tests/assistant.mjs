// Copyright (c) 2026 Kevin J. Rice
// Given the documented Python API, check completeness, search, examples and package resources.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import path from "node:path";
import test from "node:test";

const root = process.cwd();
const sourceEnv = { ...process.env, PYTHONPATH: path.join(root, "python") };
const checker = path.join(root, "tools/check_assistant.py");

test("a missing function, wrong result and failed search are detected", () => {
  const result = execFileSync(
    "python3",
    [checker, "pyrmathchemprops", "--self-test"],
    { env: sourceEnv, encoding: "utf8", timeout: 10000 },
  );
  assert.match(result, /assistant: good, 74 functions, 39 questions/);
});

test("every question ranks in the first three and every example matches", () => {
  const result = execFileSync("python3", [checker, "pyrmathchemprops"], {
    env: sourceEnv,
    encoding: "utf8",
    timeout: 10000,
  });
  assert.match(result, /assistant: good, 74 functions, 39 questions/);
});

test("the package resource equals the documentation after wheel installation", () => {
  const installedPython = process.argv[2];
  const env = { ...sourceEnv };
  if (installedPython) {
    delete env.PYTHONPATH;
    delete env.RICEMATH_CHEM_PROPS_LIB;
  }
  const code = [
    "from importlib.resources import files",
    "from pathlib import Path",
    "import sys",
    "resource = files('pyrmathchemprops').joinpath('assistant.json')",
    "assert resource.read_bytes() == Path(sys.argv[1]).read_bytes()",
    "assert sys.argv[2] == 'source' or Path(str(resource)).is_relative_to(sys.prefix)",
    "print('assistant resource: equal')",
  ].join("; ");
  const result = execFileSync(
    installedPython || "python3",
    [
      "-c",
      code,
      path.join(root, "docs/assistant/functions.json"),
      installedPython ? "wheel" : "source",
    ],
    { cwd: "/tmp", env, encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.trim(), "assistant resource: equal");
});
