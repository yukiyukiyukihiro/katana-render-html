import { isJsonRecord } from "./dynamic-fidelity-pointer";
import type { DynamicViewport, JsonValue } from "./dynamic-state";

export function stableJson(value: JsonValue): string {
  if (Array.isArray(value)) return `[${value.map(stableJson).join(",")}]`;
  if (typeof value === "object" && value !== null)
    return `{${Object.entries(value)
      .sort(([a], [b]) => a.localeCompare(b))
      .map(([key, item]) => `${JSON.stringify(key)}:${stableJson(item)}`)
      .join(",")}}`;
  return JSON.stringify(value) ?? "null";
}

export function assertOnlyKeys(
  record: Record<string, JsonValue>,
  allowed: string[],
  name: string,
): void {
  const extra = Object.keys(record).filter((key) => !allowed.includes(key));
  if (extra.length > 0) throw new Error(`Unknown ${name} fields: ${extra.join(", ")}`);
}

export function sameViewportRecord(
  value: JsonValue | undefined,
  expected: DynamicViewport & { scale: number },
): boolean {
  return (
    value !== undefined &&
    isJsonRecord(value) &&
    value.width === expected.width &&
    value.height === expected.height &&
    value.scale === expected.scale
  );
}

export function requireText(value: JsonValue | undefined, name: string): string {
  if (typeof value !== "string" || value.length === 0) throw new Error(`Invalid ${name}`);
  return value;
}

export function requireSha(value: JsonValue | undefined, name: string): string {
  const sha = requireText(value, name);
  if (!/^[a-f0-9]{64}$/.test(sha)) throw new Error(`Invalid ${name}`);
  return sha;
}

export function positiveInteger(value: JsonValue | undefined): value is number {
  return typeof value === "number" && Number.isSafeInteger(value) && value > 0;
}

export function positiveNumber(value: JsonValue | undefined): value is number {
  return typeof value === "number" && Number.isFinite(value) && value > 0;
}

export function nonNegativeNumber(value: JsonValue | undefined): value is number {
  return typeof value === "number" && Number.isFinite(value) && value >= 0;
}
