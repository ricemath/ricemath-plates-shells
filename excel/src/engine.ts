import { PlatesShellsError } from "../../wasm/js/plates-shells.js";
import type { PlatesShells } from "../../wasm/js/plates-shells.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";

type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let current: PlatesShells | undefined;
let factory: ErrorFactory = (code, message) => new Error(`${code} ${message}`);

/** Store the loaded wasm wrapper that every custom function uses. */
export function setEngine(value: PlatesShells): void {
  current = value;
}

/** The loaded wrapper; throws before `setEngine`. */
export function engine(): PlatesShells {
  if (current === undefined) throw new Error("engine is not set: call setEngine first");
  return current;
}

/** Replace the error constructor (the runtime page passes CustomFunctions.Error). */
export function setErrorFactory(value: ErrorFactory): void {
  factory = value;
}

/** Run a wrapper call and map a PlatesShellsError to an Excel error. Other exceptions pass. */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error) {
    if (error instanceof PlatesShellsError) {
      const input = error.input === "" ? "" : ` (${error.input})`;
      const text = `${error.code}${input}: ${error.reason}`;
      // Kinds 5, 6 and 7 of the uncertain calls: a bad std_dev, a bad correlation, no output left.
      const uncertain = [5, 6, 7].includes(error.status & 255);
      if (error.code === "invalid_input" || error.code === "no_value" || uncertain) {
        throw factory("#NUM!", text);
      }
      throw factory("#VALUE!", text);
    }
    throw error;
  }
}
