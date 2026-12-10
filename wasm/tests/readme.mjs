/** README test: the Node example of wasm/js/README.md runs on the built package; section order; links. */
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
  '# @ricemath/plates-shells', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence',
];

/** @param {string} text @returns {string[]} lines that name the old repository name */
const oldNameLines = text => text.split('\n').flatMap((line, i) => (line.includes('ricemath-plates-shells-rust') ? [`line ${i + 1}: ${line}`] : []));
/** @param {string} text @returns {string[]} link targets that do not start with https:// */
const badLinks = text => [...text.matchAll(/\]\(([^)]*)\)/g)].map(m => m[1]).filter(url => !url.startsWith('https://'));

const readme = readFileSync(join(js, 'README.md'), 'utf8');

test('the first Node example runs on the built package and prints the expected output', () => {
  const section = readme.split('\n## Example (Node)\n')[1]?.split('\n## ')[0];
  assert.ok(section, 'no Example (Node) section');
  const code = section.match(/```js\n([\s\S]*?)```/)?.[1];
  assert.ok(code, 'no js code block in Example (Node)');
  const expected = code.split('\n').filter(l => l.startsWith('// > ')).map(l => l.slice(5));
  assert.ok(expected.length >= 2, 'the example needs expected output in comments');
  if (!existsSync(join(js, 'plates-shells.wasm'))) {
    const build = spawnSync('bash', ['wasm/build-npm.sh'], {cwd: root, encoding: 'utf8'});
    assert.equal(build.status, 0, build.stderr);
  }
  const wrapper = pathToFileURL(join(js, 'plates-shells.js')).href;
  const dir = mkdtempSync(join(tmpdir(), 'readme-'));
  const file = join(dir, 'example.mjs');
  writeFileSync(file, code.replace('\'@ricemath/plates-shells\'', JSON.stringify(wrapper)));
  const result = spawnSync('node', [file], {encoding: 'utf8'});
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.trimEnd().split('\n'), expected);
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
