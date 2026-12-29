import fs from "node:fs";
import path from "node:path";
import { validateFontProvenance } from "./coretext-font-provenance";
import { isJsonRecord, requireJsonRecord } from "./dynamic-fidelity-pointer";
import { positiveInteger, positiveNumber } from "./dynamic-fidelity-values";
import type { JsonValue } from "./dynamic-state";
import { sha256File } from "./reference-capture";

export function requireResourceProvenance(
  value: JsonValue | undefined,
  allowIncomplete = false,
): { inventoryComplete: boolean; requests: JsonValue[] } {
  const inventory = requireJsonRecord(value, "resource provenance");
  if (
    typeof inventory.inventoryComplete !== "boolean" ||
    (!allowIncomplete && inventory.inventoryComplete !== true) ||
    !Array.isArray(inventory.requests)
  )
    throw new Error("Resource inventory is incomplete or unknown");
  const entries = inventory.requests;
  if (
    !entries.every(
      (entry) =>
        isJsonRecord(entry) &&
        typeof entry.url === "string" &&
        entry.url.length > 0 &&
        typeof entry.bodyPath === "string" &&
        path.isAbsolute(entry.bodyPath) &&
        fs.existsSync(entry.bodyPath) &&
        typeof entry.bytesSha256 === "string" &&
        /^[a-f0-9]{64}$/.test(entry.bytesSha256) &&
        entry.loaded === true &&
        sha256File(entry.bodyPath) === entry.bytesSha256,
    )
  )
    throw new Error("Resource identity or fetch outcome is unknown");
  return { inventoryComplete: inventory.inventoryComplete, requests: entries };
}

export function requireFontProvenance(
  value: JsonValue | undefined,
  allowEmpty = false,
): JsonValue[] {
  return validateFontProvenance(value, allowEmpty) as unknown as JsonValue[];
}

export function isActualGeometry(value: JsonValue): boolean {
  return (
    isJsonRecord(value) &&
    positiveInteger(value.nodeId) &&
    [value.x, value.y, value.width, value.height].every(
      (part) => typeof part === "number" && Number.isFinite(part),
    ) &&
    positiveNumber(value.width) &&
    positiveNumber(value.height)
  );
}

export function assertPointerTrace(steps: JsonValue[]): void {
  const dispatches = steps.filter(
    (step) => isJsonRecord(step) && ["move", "down", "up"].includes(String(step.kind)),
  );
  if (
    dispatches.length < 3 ||
    dispatches.length % 3 !== 0 ||
    dispatches.some(
      (step) =>
        !isJsonRecord(step) ||
        !positiveInteger(step.targetNodeId) ||
        typeof step.x !== "number" ||
        !Number.isFinite(step.x) ||
        typeof step.y !== "number" ||
        !Number.isFinite(step.y),
    )
  )
    throw new Error("Pointer dispatch trace is incomplete");
  for (let index = 0; index < dispatches.length; index += 3) {
    const group = dispatches.slice(index, index + 3);
    if (!group.every(isJsonRecord)) throw new Error("Pointer dispatch group is invalid");
    const [move, down, up] = group;
    if (
      move?.kind !== "move" ||
      down?.kind !== "down" ||
      up?.kind !== "up" ||
      move.targetNodeId !== down.targetNodeId ||
      move.targetNodeId !== up.targetNodeId ||
      move.x !== down.x ||
      move.x !== up.x ||
      move.y !== down.y ||
      move.y !== up.y
    )
      throw new Error("Pointer dispatch trace target/order/coordinates differ");
  }
}
