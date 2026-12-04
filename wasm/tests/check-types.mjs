/** Check the hand-written value declarations and named member surface. */
import assert from node:assert/strict;
import {readFileSync} from node:fs;
import * as wrapper from ../js/plates-shells.js;

const source = readFileSync(new URL(../js/plates-shells.js, import.meta.url), utf8);
const declarations = readFileSync(new URL(../js/plates-shells.d.ts, import.meta.url), utf8);
const names = (text, pattern) => [...text.matchAll(pattern)].map(match => match[1]).sort();
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const values = names(source, /^export\s+(?:async\s+)?(?:const|class|function)\s+(\w+)/gm);
assert.deepEqual(values, Object.keys(wrapper).sort());
assert.deepEqual(names(declarations, /^export\s+(?:const|class|function)\s+(\w+)/gm), values);
const body = declarations.match(/export interface Functions \{([\s\S]*?)\n\}/)?.[1];
assert.ok(body, Functions
