import { setEngine, setErrorFactory, type ExcelErrorCode } from "./engine.ts";
import * as implementations from "./functions.ts";
import { load } from "../../wasm/js/htconv.js";

declare const Office: {
  onReady(callback: () => void): void;
  STRAIGHT_FIN_EFFICIENCY_ADIABATIC_TIP: functions.straight_fin_efficiency_adiabatic_tip,
  STRAIGHT_FIN_EFFICIENCY_CONVECTIVE_TIP: functions.straight_fin_efficiency_convective_tip,
  PIN_FIN_EFFICIENCY_ADIABATIC_TIP: functions.pin_fin_efficiency_adiabatic_tip,
  PIN_FIN_EFFICIENCY_CONVECTIVE_TIP: functions.pin_fin_efficiency_convective_tip,
  CORRECTED_FIN_LENGTH: functions.corrected_fin_length,
  OVERALL_SURFACE_EFFICIENCY: functions.overall_surface_efficiency,
  ANNULAR_FIN_EFFICIENCY_ADIABATIC_TIP: functions.annular_fin_efficiency_adiabatic_tip,
  ANNULAR_FIN_EFFICIENCY_CONVECTIVE_TIP: functions.annular_fin_efficiency_convective_tip,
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

export const customFunctions: Readonly<Record<string, ScalarFn>> = Object.freeze(
  Object.fromEntries(
    Object.entries(implementations).map(([name, value]): [string, ScalarFn] => [
      name.toUpperCase(),
      value,
    ]),
  ),
);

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
  for (const [id, implementation] of Object.entries(customFunctions)) {
    CustomFunctions.associate(id, implementation);
  }
}

if ("Office" in globalThis) void registerAll();
