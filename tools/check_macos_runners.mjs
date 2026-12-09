// Gate check: no workflow under .github/workflows/ may name the retired runners macos-13 or macos-14.
// Usage: node tools/check_macos_runners.mjs [repository-root]. Exit 1 and a message per hit.
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';

const root = resolve(process.argv[2] ?? '.');
const folder = resolve(root, '.github/workflows');
const retired = /\bmacos-1[34]\b/;
let bad = 0;
for (const file of existsSync(folder) ? readdirSync(folder).filter((f) => f.endsWith('.yml')) : []) {
  const lines = readFileSync(`${folder}/${file}`, 'utf8').split(/\r?\n/);
  for (const [index, line] of lines.entries()) {
    if (retired.test(line)) {
      console.error(`gate: ERROR: retired macOS runner macos-13 or macos-14 (.github/workflows/${file}:${index + 1})`);
      bad += 1;
    }
  }
}
process.exitCode = bad === 0 ? 0 : 1;
