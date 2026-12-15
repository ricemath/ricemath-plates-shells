import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

const tool = new URL("../tools/addin.mjs", import.meta.url).pathname;
const src = (name: string): string => new URL(`../src/${name}`, import.meta.url).pathname;

function run(...args: string[]): { status: number | null; stderr: string } {
  const r = spawnSync("node", [tool, ...args], { encoding: "utf8" });
  return { status: r.status, stderr: r.stderr };
}

function scratch(): string {
  return mkdtempSync(join(tmpdir(), "addin-test-"));
}

void test("functions.json matches the JSDoc and holds 19 functions", () => {
  assert.equal(run("functions-json", "--check").status, 0);
  const json = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: unknown[] };
  assert.equal(json.functions.length, 19);
});

void test("one changed @param makes --check fail and name the function", () => {
  const dir = scratch();
  try {
    const text = readFileSync(src("functions.ts"), "utf8");
    const changed = text.replace(
      "@param e Young's modulus in force per area",
      "@param e Changed text",
    );
    assert.notEqual(changed, text);
    writeFileSync(join(dir, "functions.ts"), changed);
    const r = run("functions-json", "--check", "--src", dir);
    assert.equal(r.status, 1);
    assert.match(r.stderr, /function CIRCULAR\b/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

void test("a block without a description, and a @param without text, fail", () => {
  const dir = scratch();
  try {
    const block = (head: string, param: string): string =>
      `/**\n${head} * @customfunction DEMO\n * @param x ${param}\n */\nexport function demo(x: number): number {\n  return x;\n}\n`;
    writeFileSync(join(dir, "a.ts"), block("", "Text."));
    assert.match(
      run("functions-json", "--check", "--src", dir).stderr,
      /function DEMO.*no description/,
    );
    writeFileSync(join(dir, "a.ts"), block(" * Text.\n", ""));
    assert.match(
      run("functions-json", "--check", "--src", dir).stderr,
      /function DEMO.*has no text/,
    );
  } finally {
    rmSync(dir, { recursive: true });
  }
});

void test("the manifest passes; a wrong namespace or a missing resource fails", () => {
  assert.equal(run("check-manifest").status, 0);
  const good = readFileSync(new URL("../manifest.xml", import.meta.url), "utf8");
  const dir = scratch();
  try {
    mkdirSync(dir, { recursive: true });
    const bad = join(dir, "bad.xml");
    writeFileSync(bad, good.replace('DefaultValue="PLATESSHELLS"', 'DefaultValue="OTHER"'));
    const ns = run("check-manifest", bad);
    assert.equal(ns.status, 1);
    assert.match(ns.stderr, /namespace/);
    writeFileSync(
      bad,
      good.replace("localhost:3000/functions.json", "localhost:3000/missing.json"),
    );
    const res = run("check-manifest", bad);
    assert.equal(res.status, 1);
    assert.match(res.stderr, /missing\.json/);
  } finally {
    rmSync(dir, { recursive: true });
  }
});

void test("the map of register.ts holds every id of functions.json and no other", () => {
  const json = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  const ids = json.functions.map((fn) => fn.id).sort();
  const text = readFileSync(src("register.ts"), "utf8");
  const mapText = /const functions[^{]*\{([\s\S]*?)\n\};/.exec(text)?.[1] ?? "";
  const keys = [...mapText.matchAll(/^ {2}([A-Z][A-Z_]*): /gm)].map((m) => m[1] ?? "").sort();
  assert.deepEqual(keys, ids);
});
