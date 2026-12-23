import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { promisify } from "node:util";

const run = promisify(execFile);
const wasmPath = process.env.RICEMATH_PLATES_SHELLS_WASM;
const marker = "<!-- expected output of excel/examples/example.ts -->";
const sections = [
  "Install",
  "Quick start",
  "Functions",
  "Errors",
  "Number types",
  "Accuracy",
  "Release notes",
  "Help",
  "Technical notes",
];
const parts = [
  "**In plain words:**",
  "**Call:**",
  "**Inputs:**",
  "**Result:**",
  "**Errors:**",
  "**Example:**",
  "**Method:**",
];
const banned = [
  "## Status",
  "## Why this route",
  "## Lint and tests",
  "PLAN.md",
  "dev-0",
  "mutants",
  "fixture",
  "route O",
  "route X",
  "names no overlap",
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

await test("each function has its own section with all seven parts", async (): Promise<void> => {
  const doc = await readFile("docs/excel.md", "utf8");
  const json = JSON.parse(await readFile("excel/generated/functions.json", "utf8")) as {
    functions: { id: string }[];
  };
  const chunks = doc.split(/^### /m).slice(1);
  const uncertainty = doc.split("\n## Uncertainty\n")[1]?.split(/^## /m)[0] ?? "";
  assert.ok(uncertainty.includes("existing formulas do not change".replace("existing", "Existing")));
  for (const f of json.functions) {
    if (f.id.endsWith("_U")) {
      // The _U functions share the section Uncertainty, after the plain functions.
      assert.ok(uncertainty.includes(`PLATESSHELLS.${f.id}\``), `${f.id} is not in Uncertainty`);
      continue;
    }
    const tail = `(\`PLATESSHELLS.${f.id}\`)`;
    const chunk = chunks.find((c): boolean => (c.split("\n", 1)[0] ?? "").endsWith(tail));
    assert.ok(chunk, `no ### section for ${f.id}`);
    const body = chunk.split(/^## /m)[0] ?? "";
    for (const part of parts) {
      assert.ok(body.includes(part), `${f.id} lacks ${part}`);
    }
    assert.ok(
      body.includes("| Name | Type | Unit | Meaning | Limits |"),
      `${f.id}: no inputs table`,
    );
  }
});

await test("the page has the marker, the order and no internal text", async (): Promise<void> => {
  const doc = await readFile("docs/excel.md", "utf8");
  assert.ok(doc.trimEnd().endsWith("<!-- user-page -->"));
  assert.ok(doc.includes("https://justanyone.com"));
  assert.ok(doc.startsWith("# "));
  const order = ["**Languages:**", "\n## Install\n", "\n## Quick start\n", "\n## Functions\n"];
  let at = -1;
  for (const item of order) {
    const next = doc.indexOf(item);
    assert.ok(next > at, `${item.trim()} is missing or out of order`);
    at = next;
  }
  const body = (doc.split("\n## Technical notes")[0] ?? "").toLowerCase();
  for (const word of banned) {
    assert.ok(!body.includes(word.toLowerCase()), `banned text: ${word}`);
  }
});
