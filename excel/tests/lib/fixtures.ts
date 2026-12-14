import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const view = new DataView(new ArrayBuffer(8));
export function bits(value: number): string {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
function number(hex: string): number {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}
export function fixtures(file: string): string[] {
  return readFileSync(new URL(`../../../tests/fixtures/${file}`, import.meta.url), "utf8")
    .trimEnd()
    .split("\n")
    .filter((line) => !line.startsWith("#"))
    .slice(1)
    .map((line) => {
      const [name, method, label, , index] = line.split("\t");
      assert.ok(name && method && label && index);
      return `${name}/${method}/${label}/${index}`;
    });
}
export function results(path: string): {
  id: number;
  label: string;
  args: number[];
  output: string[];
  status: number;
  field: string;
}[] {
  const lines = readFileSync(path, "utf8").trimEnd().split("\n");
  assert.equal(lines.pop(), `END ${String(lines.length)}`);
  return lines.flatMap((line) => {
    const fields = line.split("\t");
    assert.equal(fields.length, 8);
    const [tag, precision, id, label, input, output, status, field] = fields;
    assert.equal(tag, "R");
    assert.ok(precision === "f64" || precision === "f32");
    assert.ok(label && input && output && field);
    if (precision !== "f64") return [];
    const values = output === "-" ? [] : output.split(",");
    values.forEach(number);
    return [
      {
        id: Number(id),
        label,
        args: input === "-" ? [] : input.split(",").map(number),
        output: values,
        status: Number(status),
        field,
      },
    ];
  });
}
