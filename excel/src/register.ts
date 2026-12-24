import { setEngine, setErrorFactory, type ExcelErrorCode } from "./engine.ts";
import * as plain from "./functions.ts";
import * as measured from "./functions_u.ts";
import { load } from "../../wasm/js/htconv.js";

declare const Office: {
  onReady(callback: () => void): void;
};

declare const CustomFunctions: {
  readonly ErrorCode: {
    readonly invalidNumber: string;
    readonly notAvailable: string;
    readonly invalidValue: string;
  };
  readonly Error: new (code: string, message: string) => object;
  associate(id: string, implementation: (...args: number[]) => unknown): void;
};

type ScalarFn = (...args: number[]) => number;
type RowFn = (...args: number[]) => unknown;

function upper<T>(table: Record<string, T>): Readonly<Record<string, T>> {
  return Object.freeze(
    Object.fromEntries(
      Object.entries(table).map(([name, value]): [string, T] => [name.toUpperCase(), value]),
    ),
  );
}

/** The plain functions: one number for one number. */
export const customFunctions: Readonly<Record<string, ScalarFn>> = upper<ScalarFn>(plain);

/** The functions with the suffix _U: one row of value, std_dev and note. */
export const uncertainFunctions: Readonly<Record<string, RowFn>> = upper<RowFn>(measured);

function excelError(code: ExcelErrorCode, message: string): object {
  const errorCode =
    code === "#NUM!"
      ? CustomFunctions.ErrorCode.invalidNumber
      : code === "#N/A"
        ? CustomFunctions.ErrorCode.notAvailable
        : CustomFunctions.ErrorCode.invalidValue;
  return new CustomFunctions.Error(errorCode, message);
}

export async function registerAll(): Promise<void> {
  if (!("Office" in globalThis)) return;
  await new Promise<void>((resolve): void => {
    Office.onReady(resolve);
  });
  const response = await fetch(new URL("ricemath_ht_conv_wasm.wasm", window.location.href));
  if (!response.ok)
    throw new Error(`HTCONV wasm module request failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory(excelError);
  for (const [id, implementation] of Object.entries({
    ...customFunctions,
    ...uncertainFunctions,
  })) {
    CustomFunctions.associate(id, implementation);
  }
}

if ("Office" in globalThis) void registerAll();
