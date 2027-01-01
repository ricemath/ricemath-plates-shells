/** README test: the Node examples and the function examples of wasm/js/README.md run on the built package; section order; links. */
import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {existsSync, mkdtempSync, readFileSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';
import test from 'node:test';

const root = fileURLToPath(new URL('../..', import.meta.url));
const js = join(root, 'wasm/js');
const sections = [
  '# @ricemath/plates-shells, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions',
  '## Errors', '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes',
];

/** @param {string} text @returns {string[]} lines that name the old repository name */
const oldNameLines = text => text.split('\n').flatMap((line, i) => (line.includes('ricemath-plates-shells-rust') ? [`line ${i + 1}: ${line}`] : []));
/** @param {string} text @returns {string[]} link targets that do not start with https:// */
const badLinks = text => [...text.matchAll(/\]\(([^)]*)\)/g)].map(m => m[1]).filter(url => !url.startsWith('https://') && !url.startsWith('#'));

const readme = readFileSync(join(js, 'README.md'), 'utf8');

/** Build the wasm file when it is missing; return the URL of the wrapper. */
const wrapperUrl = () => {
  if (!existsSync(join(js, 'plates-shells.wasm'))) {
    const build = spawnSync('bash', ['wasm/build-npm.sh'], {cwd: root, encoding: 'utf8'});
    assert.equal(build.status, 0, build.stderr);
  }
  return pathToFileURL(join(js, 'plates-shells.js')).href;
};
/** Run code as an ES module with the package import pointed at the built wrapper; return stdout lines. */
const runModule = (code, name) => {
  const dir = mkdtempSync(join(tmpdir(), 'readme-'));
  const file = join(dir, name);
  writeFileSync(file, code.replaceAll('\'@ricemath/plates-shells\'', JSON.stringify(wrapperUrl())));
  const result = spawnSync('node', [file], {encoding: 'utf8'});
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.trimEnd().split('\n');
};

test('the Node examples of Quick start run on the built package and print the expected output', () => {
  const section = readme.split('\n## Quick start\n')[1]?.split('\n## ')[0];
  assert.ok(section, 'no Quick start section');
  const codes = [...section.matchAll(/```js\n([\s\S]*?)```/g)].map(m => m[1]).filter(c => c.includes('// > '));
  assert.equal(codes.length, 2, 'one program with a result and one with an error');
  codes.forEach((code, i) => {
    const expected = code.split('\n').filter(l => l.startsWith('// > ')).map(l => l.slice(5));
    assert.ok(expected.length >= 1, 'the example needs expected output in comments');
    assert.deepEqual(runModule(code, `quick${i}.mjs`), expected);
  });
});

test('every function has its own section and its example output is the one on the page', () => {
  const section = readme.split('\n## Functions\n')[1]?.split('\n## ')[0];
  assert.ok(section, 'no Functions section');
  const parts = section.split('\n### ').slice(1);
  assert.equal(parts.length, 25, 'one section for each of the 25 functions');
  const dts = readFileSync(join(js, 'plates-shells.d.ts'), 'utf8');
  const declared = [...new Set([...dts.matchAll(/^ {2}([a-z][A-Za-z]*)\(/gm)].map(m => m[1]).filter(n => n !== 'call' && n !== 'constructor' && !/(?:F32|Ratio|I64)$/.test(n)))];
  assert.deepEqual(parts.map(p => p.match(/^`(\w+)`/)?.[1]).sort(), [...declared].sort());
  const calls = [];
  const expected = [];
  for (const part of parts) {
    for (const label of ['In plain words:', 'Call:', 'Inputs:', 'Result:', 'Errors:', 'Example:', 'Method:']) {
      assert.ok(part.includes(`**${label}**`), `${part.split('\n')[0]} lacks ${label}`);
    }
    const example = part.match(/```js\n([\s\S]*?)```\n\n```text\n([\s\S]*?)```/);
    assert.ok(example, `${part.split('\n')[0]} has no example with output`);
    calls.push(`{\n${example[1]}}`);
    expected.push(...example[2].trimEnd().split('\n'));
  }
  const code = `import {load} from '@ricemath/plates-shells';\nconst m = await load();\n${calls.join('\n')}\n`;
  assert.deepEqual(runModule(code, 'functions.mjs'), expected);
});

test('the single precision example of Number types prints the page output', () => {
  const section = readme.split('\n## Number types\n')[1]?.split('\n## ')[0];
  const example = section?.match(/`(console\.log[^`]*)`/)?.[1];
  const out = section?.match(/```text\n([\s\S]*?)```/)?.[1];
  assert.ok(example && out, 'no f32 example');
  const code = `import {load} from '@ricemath/plates-shells';\nconst m = await load();\n${example}\n`;
  assert.deepEqual(runModule(code, 'f32.mjs'), out.trimEnd().split('\n'));
});

test('the sections are in the order of the row', () => {
  const found = readme.split('\n').filter(l => /^#{1,2} /.test(l));
  assert.deepEqual(found, sections);
});

test('every link starts with https:// and no line names the old repository', () => {
  assert.deepEqual(badLinks(readme), []);
  assert.deepEqual(oldNameLines(readme), []);
});

test('the checks find a bad line', () => {
  assert.deepEqual(oldNameLines('a\nsee ricemath-plates-shells-rust here'), ['line 2: see ricemath-plates-shells-rust here']);
  assert.deepEqual(badLinks('[x](docs/wasm.md) [y](https://a.b)'), ['docs/wasm.md']);
});


test('the suffix number form examples print their stated outputs', () => {
  const section = readme.split('\n## Number types\n')[1]?.split('\n## ')[0];
  const example = section?.match(/```js\n([\s\S]*?)```/)?.[1];
  assert.ok(example, 'no suffix number-form examples');
  const expected = example.split('\n').filter(line => line.startsWith('// > ')).map(line => line.slice(5));
  assert.equal(expected.length, 4, 'plain, F32, I64 and mixed Ratio examples');
  const code = `import {load} from '@ricemath/plates-shells';\nconst m = await load();\n${example}\n`;
  assert.deepEqual(runModule(code, 'number-forms.mjs'), expected);
});
