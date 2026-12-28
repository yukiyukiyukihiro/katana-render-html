import { assertPointerTrace } from "./dynamic-fidelity-resources";
import {
  assertOnlyKeys,
  nonNegativeNumber,
  positiveInteger,
  stableJson,
} from "./dynamic-fidelity-values";
import type { JsonValue } from "./dynamic-state";

export function assertDetailedPointerTrace(steps: JsonValue[]): void {
  assertPointerTrace(steps);
  for (const value of steps) {
    const step = requireJsonRecord(value, "pointer dispatch step");
    assertOnlyKeys(
      step,
      ["kind", "targetNodeId", "x", "y", "preFrame", "postFrame"],
      "pointer dispatch step",
    );
    for (const frameName of ["preFrame", "postFrame"]) {
      const frame = requireJsonRecord(step[frameName], `${frameName} pointer frame`);
      assertOnlyKeys(
        frame,
        ["generation", "scrollY", "contentHeight"],
        `${frameName} pointer frame`,
      );
      if (
        !positiveInteger(frame.generation) ||
        !nonNegativeNumber(frame.scrollY) ||
        (frame.contentHeight !== undefined && !nonNegativeNumber(frame.contentHeight))
      )
        throw new Error("Pointer dispatch frame lacks actual generation or scroll");
    }
  }
}

export function assertDeliveredTransition(
  evidence: Record<string, JsonValue>,
  state: Record<string, JsonValue>,
  delivery: string,
): void {
  if (
    evidence.delivery !== delivery ||
    stableJson(requireJsonValue(state.before, "state before")) ===
      stableJson(requireJsonValue(state.after, "state after"))
  )
    throw new Error(`${delivery} operation did not prove a state transition`);
}

export function isJsonRecord(value: JsonValue): value is Record<string, JsonValue> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function requireJsonRecord(
  value: JsonValue | undefined,
  name: string,
): Record<string, JsonValue> {
  if (value === undefined || !isJsonRecord(value)) throw new Error(`Invalid ${name}`);
  return value;
}

export function requireJsonValue(value: JsonValue | undefined, name: string): JsonValue {
  if (value === undefined) throw new Error(`Missing ${name}`);
  return value;
}

export function requireJsonArray(value: JsonValue | undefined, name: string): JsonValue[] {
  if (!Array.isArray(value) || value.some((entry) => !isJsonRecord(entry)))
    throw new Error(`Unknown or invalid ${name}`);
  return value;
}
