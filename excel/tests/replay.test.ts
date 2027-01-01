import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/plates-shells.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { replayPlateCases } from "./lib/plate_cases.ts";
import { bits, fixtures, results } from "./lib/fixtures.ts";
await test("every f64 member has a custom function and every result row replays", async (): Promise<void> => {
  const path = process.env.RICEMATH_PLATES_SHELLS_RESULTS;
  assert.ok(path, "RICEMATH_PLATES_SHELLS_RESULTS is not set");
  const wasm = process.env.RICEMATH_PLATES_SHELLS_WASM;
  assert.ok(wasm, "RICEMATH_PLATES_SHELLS_WASM is not set");
  const lib = await load(readFileSync(wasm));
  setEngine(lib);
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  const bindings = new Map(
    [...source.matchAll(/@customfunction (\w+)[\s\S]*?engine\(\)\.f64\.(\w+)/g)].map(
      ([, id, member]) => [member, id?.toLowerCase()],
    ),
  );
  const custom = new Map<string, (...args: number[]) => number[][]>(Object.entries(functions));
  // Excel cells cannot carry bigint inputs. Custom functions use f64; F32 needs a separate id.
  const numberForms = /(?:F32|Ratio|I64)$/;
  for (const member of Object.keys(lib.f64).filter(
    (name) => name !== "call" && !numberForms.test(name),
  )) {
    assert.ok(custom.has(bindings.get(member) ?? ""), `missing custom function: ${member}`);
  }
  assert.equal(bindings.size, custom.size, "one custom function per wrapper member");
  const rows = results(path);
  const cases = fixtures("cases.tsv");
  assert.equal(fixtures("cases_f32.tsv").length, cases.length);
  assert.equal(rows.length, cases.length);
  const seen = new Set<string>();
  for (const [index, row] of rows.entries()) {
    const name = lib.functionNames[row.id];
    assert.ok(name, `unknown function id ${String(row.id)}`);
    const member = name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase());
    const fn = custom.get(bindings.get(member) ?? "");
    assert.ok(fn, `missing custom function: ${member}`);
    assert.equal(row.label, cases[index]);
    if (row.status === 0) {
      const actual = fn(...row.args).flat();
      assert.deepEqual(actual.map(bits), row.output, row.label);
    } else {
      const code = (row.status & 255) === 1 ? "#NUM!" : "#VALUE!";
      assert.throws(
        () => fn(...row.args),
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(code) &&
          (row.field === "-" || error.message.includes(`(${row.field})`)),
        row.label,
      );
    }
    seen.add(member);
  }
  replayPlateCases(custom, seen);
  assert.equal(seen.size, bindings.size);
  console.log(`Excel replay: ${String(rows.length)} f64 rows with equal bits; 0 unbound rows`);
});
