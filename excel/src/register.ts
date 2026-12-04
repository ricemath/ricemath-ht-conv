import { setEngine, setErrorFactory, type ExcelErrorCode } from "./engine.ts";
import * as implementations from "./functions.ts";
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
  associate(id: string, implementation: (...args: number[]) => number): void;
};

type ScalarFn = (...args: number[]) => number;

function scalarFn(value: unknown): ScalarFn {
  if (typeof value !== "function") throw new Error("HTCONV export is not a function");
  return value as ScalarFn;
}

export const customFunctions: Readonly<Record<string, ScalarFn>> = Object.freeze(
  Object.fromEntries(
    Object.entries(implementations).map(([name, value]): [string, ScalarFn] => [
      name.toUpperCase(),
      scalarFn(value),
    ]),
  ),
);

function officePresent(): boolean {
  return "Office" in globalThis;
}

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
  if (!officePresent()) return;
  await new Promise<void>((resolve): void => {
    Office.onReady((): void => {
      resolve();
    });
  });
  const response = await fetch(new URL("ricemath_ht_conv_wasm.wasm", window.location.href));
  if (!response.ok)
    throw new Error(`HTCONV wasm module request failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory(excelError);
  for (const [id, implementation] of Object.entries(customFunctions)) {
    CustomFunctions.associate(id, implementation);
  }
}

if (officePresent()) void registerAll();
