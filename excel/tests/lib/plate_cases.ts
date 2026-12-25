import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

type Custom = Map<string, (...args: number[]) => number[][]>;

/** Independent expansion rows also prove coverage of the additional worksheet functions. */
export function replayPlateCases(custom: Custom, seen: Set<string>): void {
  const samples = new Map<string, number[]>();
  for (const [file, annular] of [
    ["annular_edges.tsv", true],
    ["levy_edges.tsv", false],
  ] as const) {
    const data = readFileSync(new URL("../../../tests/data/" + file, import.meta.url), "utf8");
    for (const line of data.trimEnd().split("\n")) {
      if (line.startsWith("#") || line.startsWith("function")) continue;
      const f = line.split("\t");
      const field = (i: number): string => {
        const value = f[i];
        assert.ok(value !== undefined);
        return value;
      };
      const a = field(3).split(",").map(Number);
      const arg = (i: number): number => {
        const value = a[i];
        assert.ok(value !== undefined);
        return value;
      };
      const edge = (value: string): number => {
        const index = (
          annular ? ["ss", "clamped", "guided", "free"] : ["ss", "clamped", "free"]
        ).indexOf(value);
        assert.ok(index >= 0);
        return index;
      };
      let name: string, args: number[], index: number, oracle: number, bound: number;
      if (annular) {
        name = field(0);
        args = [...a.slice(0, 3), ...field(1).split(",").map(edge), ...a.slice(3, 6)];
        if (name === "annular_ring") args.push(arg(6));
        args.push(arg(7));
        index = Number(field(4));
        oracle = Number(field(6));
        bound = Number(field(8)) * 2 ** -52 * Number(field(7));
      } else {
        name = "levy_edges_" + field(0);
        args = [
          ...a.slice(0, 3),
          edge(field(1)),
          edge(field(2)),
          ...a.slice(3),
          Number(field(4)),
          Number(field(5)),
          Number(field(6)),
        ];
        index = Number(field(7));
        oracle = Number(field(8));
        bound = 1e-10 * Number(field(9));
      }
      const fn = custom.get(name);
      assert.ok(fn, name);
      const result = fn(...args).flat();
      const got = result[index];
      assert.ok(got !== undefined);
      assert.ok(Number.isFinite(got) && Math.abs(got - oracle) <= bound, line);
      seen.add(name.replace(/_([a-z])/g, (_, c: string): string => c.toUpperCase()));
      if (!samples.has(name)) samples.set(name, args);
    }
  }
  replayOffcentre(custom, seen);
  checkPlateExamples(custom, samples);
}

/** The off-centre reference data, read in place, at the tolerance of tests/circular_offcentre.rs. */
function replayOffcentre(custom: Custom, seen: Set<string>): void {
  const data = readFileSync(
    new URL("../../../tests/data/circular_offcentre.tsv", import.meta.url),
    "utf8",
  );
  const fn = custom.get("circular_offcentre");
  assert.ok(fn);
  let rows = 0;
  for (const line of data.trimEnd().split("\n")) {
    if (line.startsWith("#") || line.startsWith("function")) continue;
    const f = line.split("\t");
    const a = (f[3] ?? "").split(",").map(Number);
    const edge = f[1] === "clamped" ? 1 : 0;
    const got = fn(...[...a.slice(0, 3), edge, ...a.slice(3)]).flat()[Number(f[4])];
    const bound = Number(f[8]) * 2 ** -52 * Number(f[7]);
    assert.ok(got !== undefined && Math.abs(got - Number(f[6])) <= bound, line);
    rows += 1;
  }
  assert.equal(rows, 432);
  // Given an invalid input, when the function is called, then the caller gets #NUM! with its name.
  assert.throws(() => fn(12, 1, 0.3, 1, -1, 1, 0.5, 0.25, 1, 20), /#NUM!.*\(a\)/);
  assert.throws(() => fn(12, 1, 0.3, 1, 1, 1, 0.5, 0.25, 1, 0), /#NUM!.*\(terms\)/);
  seen.add("circularOffcentre");
}

function checkPlateExamples(custom: Custom, samples: Map<string, number[]>): void {
  const doc = readFileSync("docs/excel.md", "utf8");
  for (const [name, args] of samples) {
    const fn = custom.get(name);
    assert.ok(fn);
    const bad = [...args];
    bad[0] = -1;
    assert.throws(() => fn(...bad), /#NUM!/);
    const section = doc.split("### `" + name + "`")[1]?.split("\n### ")[0];
    assert.ok(section);
    const call = /=PLATESSHELLS\.\w+\(([0-9., -]+)\)/.exec(section)?.[1];
    assert.ok(call);
    const expected = /```text\n([-0-9.]+)\n```/.exec(section)?.[1];
    assert.ok(expected);
    const result = fn(...call.split(",").map(Number)).flat()[0];
    assert.ok(result !== undefined);
    assert.equal(result.toFixed(10), expected, name);
  }
  assert.equal(samples.size, 5);
}
