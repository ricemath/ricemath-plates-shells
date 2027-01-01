/** npm package test: build output, npm pack file list, install of the tarball, load() with no argument. */
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../..', import.meta.url));
const js = join(root, 'wasm/js');
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
const built = ['plates-shells.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];

/** @param {string} command @param {string[]} args @param {string} cwd */
const run = (command, args, cwd = root) => {
  const result = spawnSync(command, args, {cwd, encoding: 'utf8', maxBuffer: 1 << 26});
  assert.equal(result.status, 0, `${command} ${args.join(' ')}\n${result.stderr}`);
  return result.stdout;
};

test('wasm/build-npm.sh output is in wasm/js/ and git-ignored', () => {
  if (!built.every(file => existsSync(join(js, file)))) run('bash', ['wasm/build-npm.sh']);
  for (const file of built) {
    assert.ok(existsSync(join(js, file)), `${file} missing after wasm/build-npm.sh`);
    run('git', ['check-ignore', '-q', `wasm/js/${file}`]);
  }
});

test('package.json is publishable and its version equals Cargo.toml', () => {
  assert.equal(Object.hasOwn(pkg, 'private'), false);
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(pkg.version, cargo.match(/^version = "([^"]+)"/m)?.[1]);
  assert.deepEqual([...pkg.files].sort(), ['plates-shells.js', 'plates-shells.d.ts', 'number-forms.js', 'number-forms.d.ts', 'number-inputs.js', 'README.md', ...built].sort());
  assert.deepEqual(pkg.publishConfig, {access: 'public'});
  assert.equal(pkg.repository.directory, 'wasm/js');
});

test('package.json repository fields name the root Cargo.toml repository', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repository = cargo.match(/^repository = "([^"]+)"/m)?.[1];
  assert.ok(repository, 'Cargo.toml has no repository field');
  assert.equal(pkg.repository?.url, `git+${repository}.git`, 'package.json "repository.url" must be "git+" + Cargo.toml repository + ".git"');
  assert.ok(pkg.homepage?.startsWith(repository), 'package.json "homepage" must start with the Cargo.toml repository');
  assert.ok(pkg.bugs?.url?.startsWith(repository), 'package.json "bugs.url" must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.includes('webassembly') && pkg.keywords.includes('wasm'), 'package.json "keywords" must include "webassembly" and "wasm"');
});

/** First successful f64 line of the recorded results: function name index, arguments, result bits. */
const recorded = () => {
  const file = join(root, 'target/wasm/fixture_results.tsv');
  if (!existsSync(file)) {
    return run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-plates-shells-wasm', '--example', 'fixture_results']);
  }
  return readFileSync(file, 'utf8');
};
const view = new DataView(new ArrayBuffer(8));
/** @param {string} hex */
const number = hex => { view.setBigUint64(0, BigInt(`0x${hex}`)); return view.getFloat64(0); };
/** @param {number} value */
const bits = value => { view.setFloat64(0, value); return view.getBigUint64(0).toString(16).padStart(16, '0'); };

test('npm pack tarball installs, and load() with no argument matches the recorded results', async () => {
  const tmp = mkdtempSync(join(tmpdir(), 'plates-shells-npm-'));
  const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', tmp], js));
  const listed = packed.files.map(/** @param {{path: string}} f */ f => f.path).sort();
  assert.deepEqual(listed, ['package.json', ...pkg.files].sort(), 'tarball holds the "files" list and package.json only');
  const app = join(tmp, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"name": "probe", "private": true, "type": "module"}\n');
  run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(tmp, packed.filename)], app);
  writeFileSync(join(app, 'probe.mjs'), "export * from '@ricemath/plates-shells';\n");
  const wrapper = await import(pathToFileURL(join(app, 'probe.mjs')).href);
  const installed = join(app, 'node_modules/@ricemath/plates-shells');
  for (const file of ['package.json', ...pkg.files]) {
    const text = readFileSync(join(installed, file), 'utf8');
    assert.ok(!text.includes('ricemath-plates-shells-rust'), `${file} in the packed tarball names ricemath-plates-shells-rust`);
  }

  const line = recorded().split('\n').map(l => l.split('\t')).find(f => f[0] === 'R' && f[1] === 'f64' && f[6] === '0');
  assert.ok(line, 'no successful f64 line in the recorded results');
  const [, , id, , input, output] = line;
  const args = input.split(',').map(number);
  const packaged = await wrapper.load();
  const own = await wrapper.load(readFileSync(join(installed, 'plates-shells.wasm')));
  assert.equal(packaged.version, own.version);
  for (const m of [packaged, own]) {
    const values = Object.values(m.f64.call(m.functionNames[Number(id)], args)).map(bits);
    assert.equal(values.join(','), output);
  }
});
