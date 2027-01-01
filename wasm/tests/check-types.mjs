/** Check the hand-written value declarations and named member surface. */
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import * as wrapper from '../js/plates-shells.js';

const source = readFileSync(new URL('../js/plates-shells.js', import.meta.url), 'utf8');
const declarations = readFileSync(new URL('../js/plates-shells.d.ts', import.meta.url), 'utf8');
const names = (text, pattern) => [...text.matchAll(pattern)].map(match => match[1]).sort();
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const values = names(source, /^export\s+(?:async\s+)?(?:const|class|function)\s+(\w+)/gm);
assert.deepEqual(values, Object.keys(wrapper).sort());
assert.deepEqual(names(declarations, /^export\s+(?:const|class|function)\s+(\w+)/gm), values);
const body = declarations.match(/export interface Functions extends NumberFunctions \{([\s\S]*?)\n\}/)?.[1];
assert.ok(body, 'Functions declaration is missing');
const m = await wrapper.load(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_plates_shells_wasm.wasm'));
// Overloads (plain first, then uncertain) repeat a name in the declaration.
const numberDeclarations = readFileSync(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
const numberBody = numberDeclarations.match(/export interface NumberFunctions \{([\s\S]*?)\n\}/)?.[1];
assert.ok(numberBody, 'NumberFunctions declaration is missing');
assert.deepEqual([...new Set(names(body + numberBody, /^\s+(\w+)\(/gm))], Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f32).sort(), Object.keys(m.f64).sort());
const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
assert.equal(Object.hasOwn(pkg, 'private'), false, 'the npm package is publishable');
const cargo = readFileSync(new URL('../../Cargo.toml', import.meta.url), 'utf8');
assert.equal(pkg.version, cargo.match(/^version = "([^"]+)"/m)?.[1], 'package version equals Cargo.toml');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${values.length} value exports and ${Object.keys(m.f64).length} members`);
