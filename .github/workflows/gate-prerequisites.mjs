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
  const tools = 'c++ cargo cc clang-tidy cppcheck dotnet g++ gcc go gofumpt goimports golangci-lint java javac javadoc maturin mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove python3 ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc'.split(' ');
  const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

  // Match gate requirements to install commands, not comments or unrelated text.
  function setupRequirements(gate) {
    const required = gate.match(/for tool in \\\n([\s\S]*?)\ndo\n  require_tool/);
    assert.ok(required, 'gate must declare its required tools');
    const names = required[1].replaceAll('\\', '').trim().split(/\s+/);
    names.push(...Array.from(gate.matchAll(/^require_tool (\S+)$/gm), (match) => match[1]));
    const providers = {
      'c++': 'apt:build-essential', cc: 'apt:build-essential',
      'g++': 'apt:build-essential', gcc: 'apt:build-essential',
      'clang-tidy': 'apt:clang-tidy', cppcheck: 'apt:cppcheck',
      java: 'apt:openjdk-25-jdk', javac: 'apt:openjdk-25-jdk', javadoc: 'apt:openjdk-25-jdk',
      dotnet: 'apt:dotnet-sdk-10.0', mkoctfile: 'apt:octave-dev', nm: 'apt:binutils', octave: 'apt:octave',
      perlcritic: 'apt:libperl-critic-perl', perltidy: 'apt:perltidy', wine: 'apt:wine',
      'x86_64-w64-mingw32-gcc': 'apt:gcc-mingw-w64-x86-64',
      maturin: 'pip:maturin', ruff: 'pip:ruff',
      mh_lint: 'pip:miss_hit', mh_metric: 'pip:miss_hit', mh_style: 'pip:miss_hit',
      tsc: 'npm:typescript', eslint: 'npm:eslint', prettier: 'npm:prettier',
      gofumpt: 'go:mvdan.cc/gofumpt', goimports: 'go:golang.org/x/tools/cmd/goimports',
      staticcheck: 'go:honnef.co/go/tools/cmd/staticcheck',
      'golangci-lint': 'go:github.com/golangci/golangci-lint/v2/cmd/golangci-lint',
      cobc: 'apt:gnucobol3', R: 'apt:r-base-core', Rscript: 'apt:r-base-core',
      cargo: 'rust', rustup: 'rust', go: 'go', node: 'node',
    };
    // Ubuntu 24.04 provides these interpreters and POSIX utilities.
    const image = new Set('perl prove podchecker python3 bash git nice dirname grep find sort basename mkdir mktemp tar awk tr diff cmp cp sed cat env rm'.split(' '));
    const requirements = names.filter((name) => !image.has(name)).map((name) => {
      assert.ok(providers[name], `no setup provider for gate tool ${name}`);
      return [name, providers[name]];
    });
    for (const match of gate.matchAll(/perl -M(\S+) -e1/g)) {
      const packages = { 'FFI::Platypus': 'libffi-platypus-perl', 'Test2::V0': 'libtest2-suite-perl' };
      assert.ok(packages[match[1]], `no setup provider for Perl module ${match[1]}`);
      requirements.push([match[1], `apt:${packages[match[1]]}`]);
    }
    const pythonModules = [
      ...Array.from(gate.matchAll(/python3 -c 'import (\w+)'/g), (match) => match[1]),
      ...Array.from(gate.matchAll(/python3 -m (\w+)/g), (match) => match[1]),
    ];
    for (const module of pythonModules) {
      if (module === 'zipfile') continue; // Python 3.12 standard library.
      const packages = { pytest: 'pip:pytest', venv: 'apt:python3-venv' };
      assert.ok(packages[module], `no setup provider for Python module ${module}`);
      requirements.push([module, packages[module]]);
    }
    for (const match of gate.matchAll(/-d "\$JS_TOOLS\/node_modules\/([^"]+)"/g)) {
      if (!match[1].startsWith('.')) requirements.push([match[1], `npm:${match[1]}`]);
    }
    return requirements;
  }

  function checkSetup(gate, setup, workflow) {
    const commands = setup.replace(/\\\n/g, ' ').split('\n')
      .filter((line) => !line.trim().startsWith('#'));
    const installs = (pattern) => commands.filter((line) => pattern.test(line)).join(' ').split(/\s+/);
    const packages = {
      apt: installs(/apt-get install/), pip: installs(/python3 -m pip install/),
      npm: installs(/npm install/), go: installs(/go install/),
    };
    for (const [name, provider] of setupRequirements(gate)) {
      const [manager, pkg] = provider.split(':');
      if (manager === 'rust') {
        assert.match(workflow, /rustup toolchain install \d+\.\d+\.\d+ --profile minimal --component clippy,rustfmt/, `missing Rust setup for ${name}`);
      } else if (manager === 'node' || manager === 'go' && !pkg) {
        assert.match(workflow, new RegExp(`${manager}-version: ['"]?\\d+(?:\\.\\d+)*`), `missing ${name} setup`);
      } else {
        const token = packages[manager].find((item) => item === pkg || item.startsWith(`${pkg}==`) || item.startsWith(`${pkg}@`) || item.startsWith(`"${pkg}=`));
        assert.ok(token, `setup does not install ${name} (${pkg})`);
        if (manager !== 'apt') {
          const version = token.slice(pkg.length);
          assert.match(version, manager === 'pip' ? /^==\d+\.\d+\.\d+$/ : /^@v?\d+\.\d+\.\d+$/, `setup must pin ${name}`);
        }
      }
    }
    for (const match of gate.matchAll(/^require_target (\S+)$/gm)) {
      assert.ok(installs(/rustup target add/).includes(match[1]), `setup does not install Rust target ${match[1]}`);
    }
    const manifests = new Set(['Cargo.toml', ...Array.from(gate.matchAll(/--manifest-path ([\w/.-]+Cargo.toml)/g), (match) => match[1])]);
    for (const manifest of manifests) {
      const lock = join(dirname(manifest), 'Cargo.lock');
      if (!existsSync(join(root, lock))) continue; // A workspace member uses the root lockfile.
      const fetch = manifest === 'Cargo.toml' ? 'cargo fetch --locked' : `cargo fetch --locked --manifest-path ${manifest}`;
      assert.ok(commands.some((line) => line.trim() === fetch), `setup does not fetch ${lock}`);
    }
  }

  const gateSource = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
  const setupSource = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  const ciSource = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  test('Given all gate prerequisites, when setup is checked, then installs and lockfile fetches cover them', () => {
    checkSetup(gateSource, setupSource, ciSource);
  });
  const checkedProviders = new Set();
  for (const [name, provider] of setupRequirements(gateSource)) {
    if (checkedProviders.has(provider)) continue;
    checkedProviders.add(provider);
    if (!provider.includes(':')) continue;
    const pkg = provider.split(':')[1];
    test(`Given removed setup provider for ${name}, when prerequisites are checked, then it fails and names ${name}`, () => {
      const changed = setupSource.split(pkg).join('removed-provider');
      assert.throws(() => checkSetup(gateSource, changed, ciSource), new RegExp(name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')));
    });
  }
  for (const lock of ['Cargo.toml', 'python/pyo3/Cargo.toml']) {
    test(`Given no fetch for ${lock}, when setup is checked, then it fails and names the lockfile`, () => {
      const fetch = lock === 'Cargo.toml' ? 'cargo fetch --locked\n' : `cargo fetch --locked --manifest-path ${lock}`;
      assert.throws(() => checkSetup(gateSource, setupSource.replace(fetch, ''), ciSource), /Cargo.lock/);
    });
  }
  test('Given a new required gate tool, when setup has no provider, then it fails and names the tool', () => {
    assert.throws(() => checkSetup(`${gateSource}\nrequire_tool new-tool\n`, setupSource, ciSource), /new-tool/);
  });

  for (const target of targets) {
    test(`Given removed setup target ${target}, when prerequisites are checked, then it fails and names the target`, () => {
      assert.throws(() => checkSetup(gateSource, setupSource.replace(target, ''), ciSource), new RegExp(target));
    });
  }
  test('Given an unpinned maturin, when setup is checked, then it fails and names maturin', () => {
    assert.throws(() => checkSetup(gateSource, setupSource.replace(/maturin==[\d.]+/, 'maturin'), ciSource), /must pin maturin/);
  });
  test('Given a commented maturin install, when setup is checked, then it fails and names maturin', () => {
    const changed = setupSource.replace(/maturin==[\d.]+/, '') + '\n# python3 -m pip install maturin==1.16.0\n';
    assert.throws(() => checkSetup(gateSource, changed, ciSource), /install maturin/);
  });
  test('Given a new Python module, when setup has no provider, then it fails and names the module', () => {
    assert.throws(() => checkSetup(`${gateSource}\npython3 -c 'import missing_module'\n`, setupSource, ciSource), /missing_module/);
  });

  function runGate({ missingTool, missingTarget, rustupFails, module, component } = {}) {
    const folder = mkdtempSync(join(tmpdir(), 'chemprops-gate-'));
    try {
      const bin = join(folder, 'bin');
      mkdirSync(bin);
      mkdirSync(join(folder, 'tools'));
      copyFileSync(join(root, 'tools/gate.sh'), join(folder, 'tools/gate.sh'));
      for (const utility of ['dirname', 'grep']) {
        symlinkSync(`/usr/bin/${utility}`, join(bin, utility));
      }
      for (const tool of tools) {
        if (tool === missingTool) continue;
        let body = 'exit 0';
        if (tool === 'rustup') {
          body = rustupFails ? 'exit 9' : `printf '%s\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
        } else if (tool === 'cargo') {
          body = `if [[ "$2" == --version ]]; then\n  [[ "$1" != '${component ?? ''}' ]]\n  exit $?\nfi\necho 'unexpected cargo invocation' >&2\nexit 73`;
        } else if (tool === 'perl' || tool === 'python3') {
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
    assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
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
  test('Given CI workflow, when inspected, then events, permissions, setup and gate are configured', () => {
    const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
    assert.match(workflow, /^name: gate$/m);
    assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
    assert.match(workflow, /^permissions:\n  contents: read$/m);
    assert.match(workflow, /^jobs:\n  gate:\n    runs-on: ubuntu-24\.04$/m);
    assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n +rustup default 1\.100\.1/);
    assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
    assert.match(workflow, /node-version: 22/);
    assert.match(workflow, /go-version: '1\.26\.11'\n +cache: false/);
    const commands = ['bash .github/workflows/gate-setup.sh', 'node --test .github/workflows/gate-prerequisites.mjs', 'nice -n 10 tools/gate.sh'];
    let previous = -1;
    for (const command of commands) {
      const index = workflow.indexOf(`- run: ${command}`);
      assert.ok(index > previous, `missing or misordered CI command: ${command}`);
      previous = index;
    }
    checkActions(join(root, '.github/workflows'));
    const syntax = spawnSync('/bin/bash', ['-n', join(root, '.github/workflows/gate-setup.sh')]);
    assert.equal(syntax.status, 0, String(syntax.stderr));
  });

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
    assert.match(publish, /^    permissions:\n      contents: read\n      id-token: write\n    steps:$/m);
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

  for (const tool of tools) {
    test(`Given missing ${tool}, when gate runs, then it fails before cargo`, () => {
      expectFailure({ missingTool: tool }, `required tool ${tool} is not installed`);
    });
  }
  for (const target of targets) {
    test(`Given missing ${target}, when gate runs, then it fails with the install command`, () => {
      expectFailure({ missingTarget: target }, `required Rust target ${target} is not installed (rustup target add ${target})`);
    });
  }
  test('Given failing rustup, when gate runs, then target discovery fails explicitly', () => {
    expectFailure({ rustupFails: true }, 'cannot list installed Rust targets');
  });
  for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest']) {
    test(`Given missing ${module}, when gate runs, then module validation fails`, () => {
      const language = module === 'pytest' ? 'Python' : 'Perl';
      expectFailure({ module }, `required ${language} module ${module} is missing`);
    });
  }
  for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
    test(`Given missing ${name}, when gate runs, then component validation fails`, () => {
      expectFailure({ component }, `required Rust component ${name} is not installed`);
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
