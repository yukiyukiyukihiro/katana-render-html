import fs from "node:fs";
import path from "node:path";
import type { JsonValue } from "./dynamic-state";
import { sha256File } from "./reference-capture";
import type { Html84ConditionIdentity } from "./stage-score";
import type { CatalogStage90ConditionPlan } from "./stage-score-suite";
import { jsonRecord } from "./visual-state-fidelity-font-observation";
import type { ChromeFontIdentityCapture } from "./visual-state-fidelity-font-request";
import { stableJson } from "./visual-state-fidelity-states";

export function sameJson(left: JsonValue, right: JsonValue): boolean {
  return stableJson(left) === stableJson(right);
}

export function conditionIdentity(
  tuple: CatalogStage90ConditionPlan["conditions"][number],
  row: Record<string, JsonValue>,
): Html84ConditionIdentity {
  const viewport = jsonRecord(row.viewport, "capture viewport");
  const binarySha256 = jsonText(row.binarySha256, "capture binary SHA");
  return {
    conditionId: tuple.conditionId,
    caseId: tuple.caseId,
    state: tuple.state,
    operationKind: tuple.operationKind,
    ...(tuple.targetSelector ? { targetSelector: tuple.targetSelector } : {}),
    viewport: {
      width: jsonNumber(viewport.width, "viewport width"),
      height: jsonNumber(viewport.height, "viewport height"),
      scale: jsonNumber(viewport.scale, "viewport scale"),
    },
    sourceSha256: tuple.sourceSha256,
    binarySha256,
  };
}

export function resourceBodiesStillMatch(
  resources: ChromeFontIdentityCapture["resourceFiles"],
): boolean {
  return resources.every(
    (resource) =>
      fs.existsSync(resource.bodyPath) && sha256File(resource.bodyPath) === resource.bytesSha256,
  );
}

export function jsonArray(value: JsonValue | undefined, label: string): JsonValue[] {
  if (!Array.isArray(value)) throw new Error(`${label} is not an array`);
  return value;
}

export function stringArray(value: JsonValue | undefined, label: string): string[] {
  const items = jsonArray(value, label);
  if (!items.every((item) => typeof item === "string")) throw new Error(`${label} is invalid`);
  return items as string[];
}

export function jsonText(value: JsonValue | undefined, label: string): string {
  if (typeof value !== "string" || value.length === 0) throw new Error(`${label} is invalid`);
  return value;
}

export function jsonNumber(value: JsonValue | undefined, label: string): number {
  if (typeof value !== "number" || !Number.isFinite(value)) throw new Error(`${label} is invalid`);
  return value;
}

export function absolutePath(value: JsonValue | undefined, label: string): string {
  const resolved = jsonText(value, label);
  if (!path.isAbsolute(resolved)) throw new Error(`${label} must be absolute`);
  return resolved;
}
