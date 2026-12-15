import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { promisify } from "node:util";

const run = promisify(execFile);
const wasmPath = process.env.RICEMATH_PLATES_SHELLS_WASM;
const marker = "<!-- expected output of excel/examples/example.ts -->";
const sections = [
  "Status",
  "Functions",
  "Errors",
  "How it works",
  "Build and sideload",
  "Lint and tests",
  "Example",
];

function block(doc: string, after: string, lang: string): string {
  const start = doc.indexOf(after);
  assert.ok(start >= 0, `marker not found: ${after}`);
  const open = "```" + lang + "\n";
  const from = doc.indexOf(open, start);
  assert.ok(from >= 0, `no ${lang} block after ${after}`);
  const to = doc.indexOf("\n```", from + open.length);
  assert.ok(to >= 0, "block is not closed");
  return doc.slice(from + open.length, to);
}

await test("the example output equals the text block of docs/excel.md", async (): Promise<void> => {
  assert.ok(wasmPath, "RICEMATH_PLATES_SHELLS_WASM is not set");
  const doc = await readFile("docs/excel.md", "utf8");
  const { stdout } = await run(process.execPath, [
    "--experimental-strip-types",
    "excel/examples/example.ts",
    wasmPath,
  ]);
  const want = block(doc, marker, "text").split("\n");
  const got = stdout.trimEnd().split("\n");
  for (let i = 0; i < Math.max(want.length, got.length); i += 1) {
    assert.equal(got[i], want[i], `docs/excel.md output line ${String(i + 1)} differs`);
  }
});

await test("the ts block equals excel/examples/example.ts", async (): Promise<void> => {
  const doc = await readFile("docs/excel.md", "utf8");
  const source = await readFile("excel/examples/example.ts", "utf8");
  assert.equal(block(doc, "\nSource:\n", "ts").trimEnd(), source.trimEnd());
});

await test("the document names every id, has its sections and no TODO", async (): Promise<void> => {
  const doc = await readFile("docs/excel.md", "utf8");
  const json = JSON.parse(await readFile("excel/generated/functions.json", "utf8")) as {
    functions: { id: string }[];
  };
  assert.ok(json.functions.length > 0);
  for (const f of json.functions) {
    assert.ok(doc.includes(`PLATESSHELLS.${f.id}\``), `id ${f.id} is not in docs/excel.md`);
  }
  assert.ok(!doc.includes("TODO"));
  for (const heading of sections) {
    assert.ok(doc.includes(`\n## ${heading}\n`), `section ${heading} is missing`);
  }
  assert.ok(doc.includes("These steps are owner steps."));
});
