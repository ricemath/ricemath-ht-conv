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
      error.kind === KIND.INVALID_INPUT ||
      error.kind === KIND.NO_VALUE ||
      error.kindName === "bad_std_dev"
        ? "#NUM!"
        : "#VALUE!";
    throw errorFactory(code, error.message);
  }
}

/** An error value for a cell, with the reason in its text. */
export function cellError(code: ExcelErrorCode, message: string): unknown {
  return errorFactory(code, message);
}

interface MeasuredResult {
  value: number;
  stdDev: number;
  warnings: { kind: string; input: string }[];
  unavailable: Record<string, string>;
}

/**
 * Run a function with a standard deviation for each input and return one row: value, std_dev, note.
 * `values` are the plain arguments in order; `sds` are the standard deviations of the real inputs
 * in order; `choice` is the position of the fixed choice among the values (-1: none). An empty
 * standard deviation cell counts as 0.
 */
export function measuredRow(
  member: string,
  values: readonly number[],
  sds: readonly unknown[],
  choice: number,
): unknown[][] {
  let next = 0;
  const args = values.map((value, index) => {
    if (index === choice) return value;
    const raw = sds[next++];
    const stdDev = raw === undefined || raw === null || raw === "" ? 0 : Number(raw);
    return { value, stdDev };
  });
  const api = engine().f64 as unknown as Record<string, (...a: unknown[]) => MeasuredResult>;
  const result = call(() => (api[member] as (...a: unknown[]) => MeasuredResult)(...args));
  const reasons = Object.values(result.unavailable);
  if (reasons.length > 0) {
    const reason = reasons.join("; ");
    return [[cellError("#N/A", reason), cellError("#N/A", reason), reason]];
  }
  const warning = result.warnings[0];
  const note = warning ? `near_limit: ${warning.input}` : "";
  return [[result.value, result.stdDev, note]];
}
