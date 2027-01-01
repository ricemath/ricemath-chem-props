import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const script = fileURLToPath(import.meta.url);
const root = resolve(dirname(script), '../..');

function checkActions(directory) {
  if (!existsSync(directory)) return;
  for (const file of readdirSync(directory).filter((name) => name.endsWith('.yml'))) {
    const lines = readFileSync(join(directory, file), 'utf8').split('\n');
    for (const [index, line] of lines.entries()) {
      if (/\bmacos-1[34]\b/.test(line)) {
        throw new Error(`${file}:${index + 1}: retired macOS runner (use macos-15-intel for x86_64 or macos-15 for arm64)`);
      }
      if (!/^\s*(?:-\s*)?uses:/.test(line)) continue;
      if (!/^\s*(?:-\s*)?uses: [\w.-]+\/[\w.-]+(?:\/[\w./-]+)?@[a-fA-F0-9]{40} # \S.*$/.test(line)) {
        throw new Error(`${file}:${index + 1}: workflow actions must be pinned by full commit hash with # TAG`);
      }
    }
  }
}

if (process.argv.includes('--check-actions')) {
  try {
    checkActions(resolve('.github/workflows'));
  } catch (error) {
    console.error(`gate: ERROR: ${error.message}`);
    process.exitCode = 1;
  }
} else {
  const { test } = await import('node:test');
  const tools = 'aarch64-linux-gnu-gcc c++ cargo cc clang-tidy cobc cppcheck dotnet eslint fpm g++ gcc gfortran gnatcheck gnatformat gnatprove go gofmt gofumpt goimports golangci-lint gprbuild gprls jar java javac javadoc kotlinc make maturin mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy php podchecker prettier prove python3 R Rscript ruff rustup staticcheck swift tsc wine x86_64-w64-mingw32-gcc qemu-aarch64'.split(' ');
  const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu', 'aarch64-unknown-linux-gnu'];

  // The gate tools come from the shared gate image, so setup installs no tool and only fetches crates.
  const setupSource = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  function installerLines(setup) {
    return setup.replace(/\\\n/g, ' ').split('\n')
      .filter((line) => !line.trim().startsWith('#'))
      .filter((line) => /\b(apt-get|apt|pip3?|npm|go|rustup|cargo install|brew|dnf|yum|gem|pipx|snap|sudo)\b/.test(line));
  }
  function checkSetup(setup) {
    assert.deepEqual(installerLines(setup), [], 'gate-setup.sh must install no tool');
    assert.match(setup, /^for lock in \$\(git ls-files '\*Cargo\.lock'\); do$/m, 'setup must fetch every tracked Cargo.lock');
    assert.match(setup, /^  cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"$/m, 'setup must fetch every tracked Cargo.lock');
  }
  test('Given gate-setup.sh, when read, then it installs no tool and fetches each tracked lockfile', () => {
    checkSetup(setupSource);
  });
  for (const line of ['sudo apt-get install -y clang-tidy', 'python3 -m pip install --user pytest==9.2.0', 'npm install --global typescript@5.9.3', 'nice -n 10 go install mvdan.cc/gofumpt@v0.8.0', 'rustup target add wasm32-unknown-unknown', 'cargo install cargo-mutants']) {
    test(`Given "${line}" in setup, when setup is checked, then it fails`, () => {
      assert.throws(() => checkSetup(`${setupSource}\n${line}\n`), /must install no tool/);
    });
  }
  test('Given a commented tool install in setup, when setup is checked, then it passes', () => {
    checkSetup(`${setupSource}\n# sudo apt-get install -y clang-tidy\n`);
  });
  test('Given no tracked-lockfile loop in setup, when setup is checked, then it fails and names Cargo.lock', () => {
    assert.throws(() => checkSetup(setupSource.replace("git ls-files '*Cargo.lock'", 'git ls-files')), /Cargo\.lock/);
  });

  function runGate({ missingTool, missingTarget, rustupFails, module, component, cobolFails, rToolsShadowCompiler, preflightOnly = false } = {}) {
    const folder = mkdtempSync(join(tmpdir(), 'chemprops-gate-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      mkdirSync(join(folder, 'tools'));
      for (const name of ['@types/node', 'typescript-eslint']) {
        if (name !== module) mkdirSync(join(folder, 'js-tools/node_modules', name), { recursive: true });
      }
      if (rToolsShadowCompiler) {
        const rBin = join(folder, '.local/rlang/bin');
        mkdirSync(rBin, { recursive: true });
        writeFileSync(join(rBin, 'gcc'), '#!/bin/bash\necho "wrong C sysroot" >&2; exit 1\n');
        chmodSync(join(rBin, 'gcc'), 0o755);
      }
      const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
      if (preflightOnly) {
        writeFileSync(join(folder, 'tools/gate.sh'), gate.split('step "gate prerequisite regression tests"')[0] + "printf 'PREFLIGHT READY\\n'\n");
      } else {
        copyFileSync(join(root, 'tools/gate.sh'), join(folder, 'tools/gate.sh'));
      }
      for (const utility of ['dirname', 'grep', 'mktemp', 'rm']) {
        symlinkSync(`/usr/bin/${utility}`, join(bin, utility));
      }
      for (const tool of tools) {
        if ([missingTool].flat().includes(tool)) continue;
        let body = 'exit 0';
        if (tool === 'rustup') {
          body = rustupFails ? 'exit 9' : `printf '%s\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
        } else if (tool === 'cargo') {
          body = `if [[ "$2" == --version ]]; then\n  [[ "$1" != '${component ?? ''}' ]]\n  exit $?\nfi\necho 'unexpected cargo invocation' >&2\nexit 73`;
        } else if (tool === 'cobc' && rToolsShadowCompiler) {
          body = 'gcc';
        } else if (tool === 'cobc' && cobolFails) {
          body = 'echo "fatal error: libcob.h: No such file or directory" >&2; exit 1';
        } else if (['perl', 'python3', 'Rscript', 'gprls', 'php'].includes(tool)) {
          body = `[[ "$*" != *'${module ?? 'never-missing'}'* ]]`;
        }
        const path = join(bin, tool);
        writeFileSync(path, `#!/bin/bash\n${body}\n`);
        chmodSync(path, 0o755);
      }
      return spawnSync('/bin/bash', [join(folder, 'tools/gate.sh')], {
        env: { HOME: folder, PATH: bin, RICEMATH_JS_TOOLS: join(folder, 'js-tools') },
        encoding: 'utf8', timeout: 5000,
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  function expectFailure(options, message) {
    const result = runGate(options);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.ok(result.stderr.includes(`MISSING TOOL: ${message}`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  }

  function checkReleaseFiles(mutate = () => {}) {
    const folder = mkdtempSync(join(tmpdir(), 'chemprops-release-'));
    try {
      for (const name of ['CITATION.cff', '.zenodo.json']) {
        copyFileSync(join(root, name), join(folder, name));
      }
      mutate(folder);
      const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
      const block = gate.match(/python3 -I - <<'RELEASE_FILES'\n([\s\S]*?)\nRELEASE_FILES/);
      assert.ok(block, 'gate must contain the release files check');
      return spawnSync('python3', ['-I', '-'], {
        input: block[1], cwd: folder, encoding: 'utf8', timeout: 5000,
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  test('Given real release files, when the release step runs, then blank owner fields pass', () => {
    const result = checkReleaseFiles();
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stderr);
  });
  for (const file of ['CITATION.cff', '.zenodo.json']) {
    test(`Given a filled doi in ${file}, when the release step runs, then it fails`, () => {
      const result = checkReleaseFiles((folder) => {
        const path = join(folder, file);
        const text = readFileSync(path, 'utf8');
        writeFileSync(path, file.endsWith('.json')
          ? JSON.stringify({ ...JSON.parse(text), doi: 'invented-doi' })
          : `${text}\ndoi: "invented-doi"\n`);
      });
      assert.equal(result.error, undefined);
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.match(result.stderr, /doi/);
    });
  }

  for (const [field, value] of [
    ['title', 'different-title'], ['license', 'other-license'],
    ['doi', null], ['publication_date', 'invented-date'],
    ['creators', [{ name: 'Test', orcid: 'invented-orcid' }]],
    ['creators', []], ['creators', [{ name: 'Test' }]],
  ]) {
    test(`Given invalid Zenodo ${field} ${JSON.stringify(value)}, when the release step runs, then it fails`, () => {
      const result = checkReleaseFiles((folder) => {
        const path = join(folder, '.zenodo.json');
        const data = JSON.parse(readFileSync(path, 'utf8'));
        data[field] = value;
        writeFileSync(path, JSON.stringify(data));
      });
      assert.equal(result.status, 1, result.stdout + result.stderr);
    });
  }
  for (const [field, value] of [
    ['cff-version', '1.0.0'], ['license', '"other-license"'], ['title', '""'],
    ['orcid', '"invented-orcid"'], ['date-released', '"invented-date"'],
  ]) {
    test(`Given invalid citation ${field}, when the release step runs, then it fails`, () => {
      const result = checkReleaseFiles((folder) => {
        const path = join(folder, 'CITATION.cff');
        const text = readFileSync(path, 'utf8').replace(new RegExp(`^${field}:.*\\n`, 'm'), '');
        writeFileSync(path, `${text}\n${field}: ${value}\n`);
      });
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.match(result.stderr, new RegExp(field));
    });
  }
  test('Given explicit empty citation owner fields, when the release step runs, then it passes', () => {
    const result = checkReleaseFiles((folder) => {
      const path = join(folder, 'CITATION.cff');
      writeFileSync(path, `${readFileSync(path, 'utf8')}\norcid: ""\ndoi: ""\ndate-released: ""\n`);
    });
    assert.equal(result.status, 0, result.stderr);
  });
  test('Given malformed Zenodo JSON, when the release step runs, then it fails', () => {
    const result = checkReleaseFiles((folder) => writeFileSync(join(folder, '.zenodo.json'), '{'));
    assert.equal(result.status, 1, result.stderr);
  });
  // The gate job runs in the shared tool image with a full checkout; each rule is checked on its own below.
  function checkCi(workflow) {
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
    assert.match(workflow, /^permissions:\n  contents: read$/m);
    assert.match(workflow, /^jobs:\n  gate:\n    runs-on: ubuntu-24\.04\n    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9\n    steps:$/m);
    assert.match(workflow, /^      - uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0$/m);
    assert.match(workflow, /^      - run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
    assert.doesNotMatch(workflow, /rustup|setup-node|setup-go|dtolnay|apt-get|pip install|npm install|go install/);
    const commands = ['git config --global --add safe.directory "$GITHUB_WORKSPACE"', 'bash .github/workflows/gate-setup.sh', 'node --test .github/workflows/gate-prerequisites.mjs', 'nice -n 10 tools/gate.sh'];
    let previous = -1;
    for (const command of commands) {
      const index = workflow.indexOf(`- run: ${command}`);
      assert.ok(index > previous, `missing or misordered CI command: ${command}`);
      previous = index;
    }
  }
  test('Given CI workflow, when inspected, then the gate job runs in the pinned image with a full checkout', () => {
    checkCi(readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8'));
    checkActions(join(root, '.github/workflows'));
    const syntax = spawnSync('/bin/bash', ['-n', join(root, '.github/workflows/gate-setup.sh')]);
    assert.equal(syntax.status, 0, String(syntax.stderr));
  });
  for (const [name, change] of [
    ['a tag instead of the image digest', (text) => text.replace(/@sha256:[0-9a-f]{64}/, ':latest')],
    ['a shallow checkout', (text) => text.replace('fetch-depth: 0', 'fetch-depth: 1')],
    ['no safe.directory line', (text) => text.replace(/      - run: git config --global --add safe\.directory .*\n/, '')],
    ['a tool install step', (text) => text.replace('      - run: bash', '      - run: sudo apt-get install -y clang-tidy\n      - run: bash')],
  ]) {
    test(`Given ${name} in CI, when inspected, then it fails`, () => {
      assert.throws(() => checkCi(change(readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8'))));
    });
  }

  function checkCratePackage(cargoBody) {
    const folder = mkdtempSync(join(tmpdir(), 'chemprops-crate-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      writeFileSync(join(bin, 'cargo'), `#!/bin/bash\n${cargoBody}\n`);
      chmodSync(join(bin, 'cargo'), 0o755);
      const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
      const block = gate.match(/python3 -I - <<'CRATE_PACKAGE'\n([\s\S]*?)\nCRATE_PACKAGE/);
      assert.ok(block, 'gate must contain the crates.io package check');
      return spawnSync('python3', ['-I', '-'], {
        input: block[1], cwd: folder, encoding: 'utf8', timeout: 5000,
        env: { PATH: `${bin}:/usr/bin:/bin` },
      });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  function packageList() {
    const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: root, encoding: 'utf8', timeout: 30000,
      env: { ...process.env, PATH: `${process.env.HOME}/.cargo/bin:${process.env.PATH}` },
    });
    assert.equal(result.status, 0, result.stderr);
    return result.stdout.split('\n').filter(Boolean);
  }

  function listStub(paths) {
    return `cat <<'LIST'\n${paths.join('\n')}\nLIST`;
  }

  test('Given the package list of this repository, when the crates.io step runs, then it passes', () => {
    const result = checkCratePackage(listStub(packageList()));
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
  });
  test('Given an extra path tools/gate.sh, when the crates.io step runs, then it fails and names it', () => {
    const result = checkCratePackage(listStub([...packageList(), 'tools/gate.sh']));
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /path not allowed in the package: tools\/gate\.sh/);
  });
  test('Given a list without LICENSE-MIT, when the crates.io step runs, then it fails', () => {
    const result = checkCratePackage(listStub(packageList().filter((path) => path !== 'LICENSE-MIT')));
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /required file missing from the package: LICENSE-MIT/);
  });
  test('Given a cargo that exits 1, when the crates.io step runs, then it fails', () => {
    const result = checkCratePackage('exit 1');
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /cargo package --list failed/);
  });
  function checkReleaseWorkflow(workflow) {
    assert.match(workflow, /^name: release$/m);
    assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n\nenv:$/m);
    assert.doesNotMatch(workflow, /secrets\./);
    assert.match(workflow, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
    const publish = workflow.slice(workflow.indexOf('\n  publish-crate:\n'));
    assert.ok(publish.length > 1, 'missing job publish-crate');
    assert.match(publish, /^    needs: check$/m);
    assert.match(publish, /^    environment: crates-io$/m);
    assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write\n      attestations: write\n    steps:$/m);
    assert.match(publish, /uses: rust-lang\/crates-io-auth-action@[a-f0-9]{40} # v\S+/);
    assert.match(publish, /- run: cargo publish --locked\n +if: steps\.exists\.outputs\.found == 'false'\n +env:\n +CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
    const check = workflow.slice(workflow.indexOf('\n  check:\n'), workflow.indexOf('\n  publish-crate:\n'));
    assert.ok(check.includes('cargo test --workspace --locked --release'), 'check job misses the test run');
    assert.doesNotMatch(check, /tools\/gate\.sh/);
    for (const line of workflow.split('\n').filter((item) => /^\s*(?:-\s*)?uses:/.test(item))) {
      assert.match(line, /@[a-f0-9]{40} # \S+$/);
    }
  }
  const releaseWorkflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  test('Given release workflow, when read, then tag trigger, organisation token, environment and pins hold', () => {
    checkReleaseWorkflow(releaseWorkflow);
  });
  test('Given a workflow with the token at job level, when checked, then it fails', () => {
    const changed = releaseWorkflow.replace('    environment: crates-io\n',
      '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n');
    assert.notEqual(changed, releaseWorkflow);
    assert.throws(() => checkReleaseWorkflow(changed));
  });
  test('Given a workflow with the token in a second step, when checked, then it fails', () => {
    const changed = `${releaseWorkflow.trimEnd()}\n      - run: echo again\n        env:\n          CARGO_REGISTRY_TOKEN: \${{ secrets.CARGO_REGISTRY_TOKEN }}\n`;
    assert.throws(() => checkReleaseWorkflow(changed));
  });

  test('Given tools/gate.sh, when searched for a call of have, then none is found and have() is not defined', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    assert.doesNotMatch(gate, /(?:^|[^A-Za-z0-9_])have(?:[^A-Za-z0-9_]|$)/);
    assert.doesNotMatch(gate, /have\(\)/);
  });

  test('Given XLL link flags, when a TLS DLL is built, then no external libgcc DLL is needed', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const flags = gate.match(/^XLL_FLAGS="([^"]+)"/m);
    assert.ok(flags, 'gate must declare the XLL flags');
    const folder = mkdtempSync(join(tmpdir(), 'chemprops-xll-'));
    try {
      const source = join(folder, 'tls.c');
      const dll = join(folder, 'tls.dll');
      writeFileSync(source, [
        'static _Thread_local volatile double value;',
        '__declspec(dllexport) double sample(double input);',
        'double sample(double input) { value = input; return value; }',
        '',
      ].join('\n'));
      const result = spawnSync('x86_64-w64-mingw32-gcc', [
        ...flags[1].split(' '), '-shared', source, '-o', dll,
      ], { cwd: root, encoding: 'utf8', timeout: 10000 });
      assert.equal(result.error, undefined);
      assert.equal(result.status, 0, result.stderr);
      assert.equal(readFileSync(dll).includes(Buffer.from('libgcc_s_seh-1.dll\0')), false,
        'XLL thread-local storage must not require an unstaged libgcc runtime DLL');
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  });

  function checkWheels(mutate = () => {}) {
    const folder = mkdtempSync(join(tmpdir(), 'chemprops-wheels-'));
    try {
      mkdirSync(join(folder, '.github/workflows'), { recursive: true });
      writeFileSync(join(folder, '.github/workflows/wheels.yml'), readFileSync(join(root, '.github/workflows/wheels.yml'), 'utf8'));
      mutate(join(folder, '.github/workflows/wheels.yml'));
      const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
      const block = gate.match(/python3 -I - <<'WHEELS_PUBLISH'\n([\s\S]*?)\nWHEELS_PUBLISH/);
      assert.ok(block, 'gate must contain the wheels publish check');
      return spawnSync('python3', ['-I', '-'], { input: block[1], cwd: folder, encoding: 'utf8', timeout: 5000 });
    } finally {
      rmSync(folder, { recursive: true, force: true });
    }
  }

  test('Given the real wheels.yml, when the wheels publish check runs, then it passes', () => {
    const result = checkWheels();
    assert.equal(result.status, 0, result.stderr);
  });
  test('Given wheels.yml without the publish job, when the wheels publish check runs, then it fails', () => {
    const result = checkWheels((path) => writeFileSync(path, readFileSync(path, 'utf8').replace(/\n  publish:\n[\s\S]*$/, '\n')));
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /no publish job/);
  });
  test('Given wheels.yml with an unpinned action, when the wheels publish check runs, then it fails', () => {
    const result = checkWheels((path) => writeFileSync(path, readFileSync(path, 'utf8').replace(/pypa\/gh-action-pypi-publish@\w+ # v1\.14\.3/, 'pypa/gh-action-pypi-publish@v1')));
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /must use pinned pypa\/gh-action-pypi-publish/);
  });
  test('Given wheels.yml still on the v* tag, when the wheels publish check runs, then it fails', () => {
    const result = checkWheels((path) => writeFileSync(path, readFileSync(path, 'utf8').replace('tags: ["py-v*"]', 'tags: ["v*"]')));
    assert.equal(result.status, 1, result.stdout + result.stderr);
  });

  test('Given all prerequisites, when preflight runs, then checks can start', () => {
    const result = runGate({ preflightOnly: true });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal(result.stdout, 'PREFLIGHT READY\n');
    assert.equal(result.stderr, '');
  });

  test('Given the executable list, when tested, then every gate executable has a missing-tool case', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const list = gate.split('\nrequire_tools \\\n')[1].split('\nexport ')[0].replaceAll('\\', '').trim().split(/\s+/);
    assert.deepEqual(list.filter((tool) => !tools.includes(tool)), []);
    assert.ok(gate.indexOf('export RICEMATH_REPO_TESTS=1') < gate.indexOf('step "cargo test"'));
  });

  for (const [language, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
    test(`Given no ${tool}, when ${language} gate runs, then it fails by name`, () => {
      const result = spawnSync('/bin/bash', [join(root, language, 'gate.sh')], {
        env: { PATH: '/nonexistent', HOME: tmpdir() }, encoding: 'utf8', timeout: 1000,
      });
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.equal(result.stderr.trim(), `MISSING TOOL: ${tool}`);
      assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
    });
  }

  test('Given a fresh checkout, when gate regression tests start, then joined files already exist', () => {
    const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
    const joinAt = gate.indexOf('python3 -I tools/parts.py --write');
    assert.ok(joinAt >= 0 && joinAt < gate.indexOf('node --test .github/workflows/gate-prerequisites.mjs'));
  });

  for (const module of ['build', 'maturin']) {
    test(`Given no Python module ${module}, when preflight runs with the maturin program, then checks can start`, () => {
      const result = runGate({ module, preflightOnly: true });
      assert.equal(result.status, 0, result.stdout + result.stderr);
      assert.equal(result.stdout, 'PREFLIGHT READY\n');
      assert.equal(result.stderr, '');
    });
  }

  test('Given no ruff, when lint configuration is checked, then it fails by name', () => {
    // Standalone runs need the same joined baseline as the gate, even in a fresh checkout.
    const joined = spawnSync('/usr/bin/python3', ['-I', 'tools/parts.py', '--write'], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(joined.status, 0, joined.stdout + joined.stderr);
    const result = spawnSync('/usr/bin/python3', ['-I', 'tools/lint/check_lints.py'], {
      cwd: root, env: { ...process.env, PATH: '/nonexistent' }, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stdout + result.stderr, /MISSING TOOL: ruff/);
  });

  test('Given several absent tools, when preflight runs, then it names every tool at once', () => {
    const result = runGate({ missingTool: ['gcc', 'go', 'node'] });
    assert.equal(result.status, 1, result.stdout + result.stderr);
    for (const tool of ['gcc', 'go', 'node']) assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}\n`), result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /GATE GREEN|unexpected cargo invocation/);
  });

  test('Given gate scripts, when searched, then no missing prerequisite is skipped', () => {
    for (const path of ['tools/gate.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh']) {
      assert.doesNotMatch(readFileSync(join(root, path), 'utf8'), /SKIPPED/, path);
    }
  });

  for (const tool of tools) {
    test(`Given missing ${tool}, when gate runs, then it fails before cargo`, () => {
      expectFailure({ missingTool: tool }, tool === 'qemu-aarch64' ? 'qemu-aarch64 or qemu-aarch64-static' : tool);
    });
  }
  for (const target of targets) {
    test(`Given missing ${target}, when gate runs, then it fails by target name`, () => {
      expectFailure({ missingTarget: target }, `Rust target ${target}`);
    });
  }
  test('Given GCC in the R tools directory, when preflight runs, then it keeps the gate C compiler', () => {
    const result = runGate({ rToolsShadowCompiler: true, preflightOnly: true });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal(result.stdout, 'PREFLIGHT READY\n');
    assert.equal(result.stderr, '');
  });

  test('Given cobc without its C headers, when preflight runs, then it fails before checks start', () => {
    expectFailure({ cobolFails: true }, 'GnuCOBOL C toolchain (libcob headers and library)');
  });

  test('Given failing rustup, when gate runs, then target discovery fails explicitly', () => {
    expectFailure({ rustupFails: true }, 'rustup target list --installed');
  });
  for (const [module, name] of [
    ['FFI::Platypus', 'Perl module FFI::Platypus'], ['Test2::V0', 'Perl module Test2::V0'],
    ...['pytest', 'pip', 'venv'].map((name) => [name, `Python module ${name}`]),
    ...['testthat', 'codetools'].map((name) => [name, `R module ${name}`]),
    ['aunit', 'AUnit'], ['extension_loaded', 'PHP extension ffi'],
    ['@types/node', 'Node package @types/node'], ['typescript-eslint', 'Node package typescript-eslint'],
  ]) {
    test(`Given missing ${name}, when gate runs, then module validation fails`, () => {
      expectFailure({ module }, name);
    });
  }
  for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
    test(`Given missing ${name}, when gate runs, then component validation fails`, () => {
      expectFailure({ component }, `Rust component ${name}`);
    });
  }
  for (const [name, content, status, pattern = /ci.yml:1: workflow actions must be pinned/] of [
    ['absent workflows', null, 0],
    ['unpinned action', '      - uses: actions/checkout@v4\n', 1],
    ['pinned action', `      - uses: actions/checkout@${'a'.repeat(40)} # v4\n`, 0],
    ['retired runner macos-13', '        os: macos-13\n', 1, /ci.yml:1: retired macOS runner/],
    ['retired runner macos-14', '    runs-on: macos-14\n', 1, /ci.yml:1: retired macOS runner/],
    ['current runners', '        os: macos-15-intel\n        os: macos-15\n        os: macos-latest\n', 0],
  ]) {
    test(`Given ${name}, when workflow actions are checked, then status is ${status}`, () => {
      const folder = mkdtempSync(join(tmpdir(), 'chemprops-actions-'));
      try {
        if (content !== null) {
          mkdirSync(join(folder, '.github/workflows'), { recursive: true });
          writeFileSync(join(folder, '.github/workflows/ci.yml'), content);
        }
        const result = spawnSync(process.execPath, [script, '--check-actions'], {
          cwd: folder, encoding: 'utf8', timeout: 5000,
        });
        assert.equal(result.status, status, result.stderr);
        if (status !== 0) assert.match(result.stderr, pattern);
      } finally {
        rmSync(folder, { recursive: true, force: true });
      }
    });
  }
}
