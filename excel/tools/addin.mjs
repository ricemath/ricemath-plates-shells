// Add-in tool: functions.json from the JSDoc, manifest check, and the add-in build. Standard library only.
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const WASM = "ricemath_plates_shells_wasm.wasm";
const URL_BASE = "https://localhost:3000/";
/** Files the build writes, relative to the build folder. Every manifest URL must be one of them. */
export const BUILD_FILES = ["functions.html", "functions.json", "excel/src/register.js", WASM];

function fail(message) {
  throw new Error(message);
}

/** Parse the `@customfunction` blocks of one source text. */
export function parseSource(text, file) {
  const found = [];
  const re = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\)\s*:\s*([^{]+?)\s*\{/g;
  for (const m of text.matchAll(re)) {
    const lines = m[1].split("\n").map((l) => l.replace(/^\s*\*? ?/, "").trimEnd());
    const tags = [];
    const head = [];
    for (const line of lines) {
      if (line.startsWith("@")) tags.push(line);
      else if (tags.length > 0) {
        if (line !== "") tags[tags.length - 1] += ` ${line}`;
      } else if (line !== "") head.push(line);
    }
    const tag = tags.find((t) => t.startsWith("@customfunction"));
    if (tag === undefined) continue;
    if (/Reserved ABI member/.test(m[1])) continue;
    const id = tag.slice("@customfunction".length).trim();
    if (id === "") fail(`${file}: a @customfunction block has no id`);
    if (head.length === 0) fail(`function ${id}: the block has no description`);
    const docs = new Map();
    for (const t of tags.filter((x) => x.startsWith("@param "))) {
      const [, name, ...words] = t.split(/\s+/);
      if (words.length === 0) fail(`function ${id}: @param ${name} has no text`);
      docs.set(name, words.join(" "));
    }
    const args = m[3]
      .split(",")
      .map((a) => a.trim())
      .filter((a) => a !== "");
    const parameters = args.map((a) => {
      const [name, type] = a.split(":").map((s) => s.trim());
      const description = docs.get(name);
      if (description === undefined) fail(`function ${id}: parameter ${name} has no @param`);
      if (type !== "number")
        fail(`function ${id}: parameter ${name} has type ${type}, expected number`);
      return { name, description, type: "number", dimensionality: "scalar" };
    });
    if (docs.size !== parameters.length)
      fail(`function ${id}: @param names differ from the parameters`);
    const matrix = m[4].trim() === "number[][]";
    found.push({
      id,
      name: id,
      description: head.join(" "),
      parameters,
      result: { type: "number", dimensionality: matrix ? "matrix" : "scalar" },
    });
  }
  return found;
}

export function buildFunctions(srcDir) {
  const all = [];
  for (const f of readdirSync(srcDir)
    .filter((n) => n.endsWith(".ts"))
    .sort()) {
    all.push(...parseSource(readFileSync(join(srcDir, f), "utf8"), f));
  }
  return `${JSON.stringify({ functions: all }, null, 2)}\n`;
}

function option(args, name, fallback) {
  const i = args.indexOf(name);
  return i < 0 ? fallback : (args[i + 1] ?? fail(`${name} needs a value`));
}

function functionsJson(args) {
  const out = option(args, "--out", join(root, "excel/generated/functions.json"));
  const text = buildFunctions(option(args, "--src", join(root, "excel/src")));
  if (args.includes("--check")) {
    const have = existsSync(out) ? readFileSync(out, "utf8") : "";
    if (have === text) return;
    const want = text.split("\n");
    const got = have.split("\n");
    let n = 0;
    while (n < want.length && want[n] === got[n]) n += 1;
    let id = "(none)";
    for (let i = n; i >= 0; i -= 1) {
      const hit = /"id": "(\w+)"/.exec(want[i] ?? "");
      if (hit) {
        id = hit[1];
        break;
      }
    }
    fail(
      `functions.json differs at line ${n + 1} (function ${id}): wanted ${want[n] ?? "(end)"}, found ${got[n] ?? "(end)"}`,
    );
  }
  mkdirSync(dirname(out), { recursive: true });
  writeFileSync(out, text);
}

/** Check that the tags of a text open and close in order; returns the tag count. */
function wellFormed(text) {
  const stack = [];
  for (const m of text
    .replace(/<!--[\s\S]*?-->/g, "")
    .matchAll(/<(\/?)([\w:.-]+)((?:"[^"]*"|[^>"])*?)(\/?)>/g)) {
    if (m[4] === "/") continue;
    if (m[1] === "") stack.push(m[2]);
    else if (stack.pop() !== m[2]) fail(`manifest is not well formed at </${m[2]}>`);
  }
  if (stack.length > 0) fail(`manifest is not well formed: <${stack.pop()}> is not closed`);
}

function checkManifest(args) {
  const text = readFileSync(args[0] ?? join(root, "excel/manifest.xml"), "utf8");
  wellFormed(text);
  const guid = /<Id>([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})<\/Id>/i.exec(
    text,
  );
  if (guid === null) fail("manifest has no GUID in <Id>");
  const ns = /<bt:String id="Functions\.Namespace" DefaultValue="([^"]*)"/.exec(text);
  if (ns?.[1] !== "PLATESSHELLS")
    fail(`manifest namespace is ${ns?.[1] ?? "missing"}, expected PLATESSHELLS`);
  const pkg = JSON.parse(readFileSync(join(root, "excel/package.json"), "utf8"));
  const version = /<Version>([^<]*)<\/Version>/.exec(text)?.[1];
  if (version !== `${pkg.version}.0`)
    fail(`manifest Version is ${version}, expected ${pkg.version}.0`);
  const urls = [...text.matchAll(/(?:DefaultValue|resid)="(https?:\/\/[^"]*)"/g)].map((m) => m[1]);
  for (const url of urls) {
    if (!url.startsWith(URL_BASE) || !BUILD_FILES.includes(url.slice(URL_BASE.length))) {
      fail(`manifest URL ${url} is not a file the build writes`);
    }
  }
}

function copy(from, to) {
  mkdirSync(dirname(to), { recursive: true });
  copyFileSync(from, to);
}

function build(args) {
  const out = resolve(args[0] ?? fail("build needs an output folder"));
  const tsc = spawnSync(
    "tsc",
    [
      "-p",
      join(root, "excel/tsconfig.json"),
      "--noEmit",
      "false",
      "--outDir",
      out,
      "--rootDir",
      root,
    ],
    { stdio: "inherit" },
  );
  if (tsc.status !== 0) fail("tsc failed");
  copy(join(root, "wasm/js/plates-shells.js"), join(out, "wasm/js/plates-shells.js"));
  const wasm = join(root, "target/wasm", WASM);
  if (existsSync(wasm)) copy(wasm, join(out, WASM));
  else console.log(`SKIPPED: ${WASM} is not built; the module is not copied`);
  copy(join(root, "excel/src/functions.html"), join(out, "functions.html"));
  functionsJson(["--out", join(out, "functions.json")]);
  copy(join(root, "excel/manifest.xml"), join(out, "manifest.xml"));
  for (const f of [...BUILD_FILES, "manifest.xml"]) {
    if (f === WASM && !existsSync(wasm)) continue;
    if (!existsSync(join(out, f))) fail(`build file ${f} is missing`);
  }
}

const commands = { "functions-json": functionsJson, "check-manifest": checkManifest, build };
if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [command, ...rest] = process.argv.slice(2);
  try {
    (
      commands[command] ??
      (() => fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>"))
    )(rest);
  } catch (error) {
    console.error(`addin.mjs: ${error.message}`);
    process.exit(1);
  }
}
