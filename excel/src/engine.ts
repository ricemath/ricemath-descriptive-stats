import { STATUS, StatsError } from "../../wasm/js/stats.js";
import type { Functions } from "../../wasm/js/stats.js";

/** Excel custom-function error codes. Part 4 passes these to `CustomFunctions.Error`. */
export const ExcelErrorCode = Object.freeze({
  num: "#NUM!",
  na: "#N/A",
  value: "#VALUE!",
} as const);

export type ExcelErrorCode = (typeof ExcelErrorCode)[keyof typeof ExcelErrorCode];

/** Office.js `CustomFunctions.Error`: `new (code, message)`. */
export type ErrorFactory = new (code: string, message: string) => Error;

class DefaultExcelError extends Error {
  readonly code: string;
  constructor(code: string, message: string) {
    super(message);
    this.name = "ExcelError";
    this.code = code;
  }
}

let errorFactory: ErrorFactory = DefaultExcelError;

/** Replace the error constructor. Part 4 passes `CustomFunctions.Error`. */
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** The error value for a limit that does not exist: the cell shows `#N/A`, never a number. */
export function absent(): Error {
  return new errorFactory(ExcelErrorCode.na, "the limit does not exist");
}

export interface Engine {
  readonly f64: Functions;
}

let installed: Engine | undefined;

export function setEngine(next: Engine): void {
  installed = next;
}

/** The loaded wrapper. Throws until `setEngine` has been called. */
export function engine(): Engine {
  if (installed === undefined) {
    throw new Error("engine() called before setEngine");
  }
  return installed;
}

function mapsToNum(error: StatsError): boolean {
  if (error.code === "invalid_input" || error.code === "no_value") {
    return true;
  }
  const kind = error.status & 0xff;
  return kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE;
}

/**
 * Run `fn`. `StatsError` of kind invalid input or no value becomes `#NUM!` and names
 * the input; every other `StatsError` becomes `#VALUE!`. Any other exception is unchanged.
 */
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (caught: unknown) {
    if (!(caught instanceof StatsError)) {
      // eslint-disable-next-line @typescript-eslint/only-throw-error -- non-StatsError exceptions pass through unchanged
      throw caught;
    }
    const code: ExcelErrorCode = mapsToNum(caught) ? ExcelErrorCode.num : ExcelErrorCode.value;
    const named = caught.input.length > 0 ? `${code} (${caught.input})` : code;
    throw new errorFactory(code, `${named}: ${caught.reason}`);
  }
}
