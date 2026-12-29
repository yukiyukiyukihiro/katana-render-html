import fs from "node:fs";
import path from "node:path";
import { REQUIRED_DESTINATIONS } from "./compare-toc-evidence-options";
import type { JsonValue } from "./dynamic-state";

export function sameDestinations(
  krrEntries: Map<string, { [key: string]: JsonValue }>,
  chromeEntries: Map<string, { [key: string]: JsonValue }>,
): boolean {
  if (krrEntries.size !== REQUIRED_DESTINATIONS.size) return false;
  for (const destination of REQUIRED_DESTINATIONS) {
    if (!krrEntries.has(destination) || !chromeEntries.has(destination)) return false;
  }
  return true;
}

export function targetVisibility(
  declared: JsonValue | undefined,
  targetTop: JsonValue | undefined,
  targetHeight: JsonValue | undefined,
  viewportHeight: number,
): boolean {
  if (
    declared !== true ||
    typeof targetTop !== "number" ||
    !Number.isFinite(targetTop) ||
    typeof targetHeight !== "number" ||
    !Number.isFinite(targetHeight) ||
    targetHeight <= 0
  )
    return false;
  return targetTop < viewportHeight && targetTop + targetHeight > 0;
}

export function uniqueEntries(
  entries: Array<{ [key: string]: JsonValue }>,
  width: number,
  kind: string,
): Map<string, { [key: string]: JsonValue }> {
  const result = new Map<string, { [key: string]: JsonValue }>();
  for (const entry of entries) {
    const destination = entryDestination(entry, kind);
    if (result.has(destination))
      throw new Error(`duplicate ${kind} destination: ${width}/${destination}`);
    result.set(destination, entry);
  }
  return result;
}

function entryDestination(entry: { [key: string]: JsonValue }, kind: string): string {
  if (typeof entry.destination === "string" && entry.destination.length > 0)
    return entry.destination;
  if (kind === "Chrome" && typeof entry.href === "string" && entry.href.startsWith("#"))
    return entry.href.slice(1);
  throw new Error(`invalid ${kind} destination`);
}

export function text(value: JsonValue | undefined): string {
  if (typeof value !== "string" || value.length === 0) throw new Error("invalid text");
  return value;
}

export function viewportValue(value: JsonValue | undefined): {
  width: number;
  height: number;
  scale: number;
} {
  if (typeof value === "object" && value !== null && !Array.isArray(value)) {
    if (
      typeof value.width !== "number" ||
      typeof value.height !== "number" ||
      typeof value.scale !== "number"
    )
      throw new Error("invalid viewport");
    return value as { width: number; height: number; scale: number };
  }
  throw new Error("invalid viewport");
}

export function finiteNumber(value: JsonValue | undefined): number {
  if (typeof value !== "number" || !Number.isFinite(value)) throw new Error("invalid number");
  return value;
}

export function file(value: JsonValue | undefined): string {
  const result = path.resolve(text(value));
  if (!fs.existsSync(result) || fs.lstatSync(result).isSymbolicLink())
    throw new Error(`missing or symlinked PNG: ${result}`);
  return result;
}

export function strictFile(value: JsonValue | undefined, kind: string): string {
  const result = path.resolve(text(value));
  if (!fs.existsSync(result) || fs.lstatSync(result).isSymbolicLink())
    throw new Error(`missing or symlinked ${kind}: ${result}`);
  if (!fs.statSync(result).isFile()) throw new Error(`${kind} is not a file: ${result}`);
  return result;
}

export function pointerValid(value: JsonValue | undefined, width: number, height: number): boolean {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  return (
    typeof value.x === "number" &&
    Number.isFinite(value.x) &&
    typeof value.y === "number" &&
    Number.isFinite(value.y) &&
    value.x >= 0 &&
    value.x < width &&
    value.y >= 0 &&
    value.y < height
  );
}
