import fs from "node:fs";
import path from "node:path";
import { requireJsonRecord } from "./dynamic-fidelity-pointer";
import { isActualGeometry } from "./dynamic-fidelity-resources";
import {
  assertOnlyKeys,
  nonNegativeNumber,
  positiveInteger,
  positiveNumber,
  requireSha,
} from "./dynamic-fidelity-values";
import type { JsonValue } from "./dynamic-state";
import { sha256File } from "./reference-capture";

export function readOptionalCapture(
  report: Record<string, JsonValue>,
  conditionId: string,
): { capturePath?: string; captureSha256?: string } {
  const hasCapturePath = typeof report.capturePath === "string";
  const hasCaptureSha = typeof report.captureSha256 === "string";
  if (hasCapturePath !== hasCaptureSha)
    throw new Error("Unknown report capture identity is partial");
  if (!hasCapturePath || !hasCaptureSha) return {};
  return verifyCaptureArtifact(
    report.capturePath as string,
    report.captureSha256 as string,
    conditionId,
  );
}

export function requireUnknownFrame(value: JsonValue): {
  generation: number;
  contentHeight?: number;
  scrollY?: number;
} {
  const frame = requireJsonRecord(value, "unknown frame observation");
  assertOnlyKeys(frame, ["generation", "contentHeight", "scrollY"], "unknown frame");
  if (!positiveInteger(frame.generation)) throw new Error("Unknown frame generation is invalid");
  if (frame.contentHeight !== undefined && !positiveNumber(frame.contentHeight))
    throw new Error("Unknown frame content height is invalid");
  if (frame.scrollY !== undefined && !nonNegativeNumber(frame.scrollY))
    throw new Error("Unknown frame scroll is invalid");
  return {
    generation: frame.generation,
    ...(typeof frame.contentHeight === "number" ? { contentHeight: frame.contentHeight } : {}),
    ...(typeof frame.scrollY === "number" ? { scrollY: frame.scrollY } : {}),
  };
}

export function requireUnknownGeometry(value: JsonValue): JsonValue[] {
  if (!Array.isArray(value) || !value.every(isActualGeometry))
    throw new Error("Unknown report geometry is invalid");
  return value;
}

function verifyCaptureArtifact(
  capturePath: string,
  captureSha: string,
  conditionId: string,
): { capturePath: string; captureSha256: string } {
  const resolvedCapture = path.resolve(capturePath);
  if (!fs.existsSync(resolvedCapture) || fs.lstatSync(resolvedCapture).isSymbolicLink())
    throw new Error(`Missing or indirect catalog capture: ${conditionId}`);
  const captureSha256 = requireSha(captureSha, "capture SHA");
  if (sha256File(resolvedCapture) !== captureSha256)
    throw new Error(`Catalog capture PNG digest mismatch: ${conditionId}`);
  return { capturePath: resolvedCapture, captureSha256 };
}
