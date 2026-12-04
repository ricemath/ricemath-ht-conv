import { HtconvError, KIND } from "../../wasm/js/htconv.js";
import type { Htconv } from "../../wasm/js/htconv.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let activeEngine: Htconv | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Htconv): void {
  activeEngine = value;
}

export function engine(): Htconv {
  if (!activeEngine) throw new Error("HTCONV engine has not been initialized");
  return activeEngine;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof HtconvError)) throw error;
    const code =
      error.kind === KIND.INVALID_INPUT || error.kind === KIND.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}
