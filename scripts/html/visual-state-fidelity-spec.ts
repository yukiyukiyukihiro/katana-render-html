import path from "node:path";

export const INPUT_STATE_OPERATIONS = [
  "empty",
  "filled",
  "selected",
  "expanded",
  "disabled",
  "focus-visible",
] as const;

export type InputStateOperation = (typeof INPUT_STATE_OPERATIONS)[number];

export const INPUT_STATE_FIXTURE = path.resolve("tests/fixtures/html/aspects/input-state.html");

export const STATE_EXPRESSION =
  "JSON.parse(document.querySelector('#state-summary').textContent || '{}')";

export interface VisualStateSpec {
  caseId: string;
  state: string;
  targetSelector?: string;
  operationKind: string;
  expression: string;
}
