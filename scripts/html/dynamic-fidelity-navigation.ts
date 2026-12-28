import fs from "node:fs";
import path from "node:path";
import {
  assertDetailedPointerTrace,
  requireJsonArray,
  requireJsonRecord,
} from "./dynamic-fidelity-pointer";
import {
  assertOnlyKeys,
  nonNegativeNumber,
  positiveInteger,
  positiveNumber,
  requireSha,
  requireText,
  stableJson,
} from "./dynamic-fidelity-values";
import type { JsonValue } from "./dynamic-state";
import { sha256File } from "./reference-capture";

export function assertAllNavigationCaptures(
  evidence: Record<string, JsonValue>,
  operationSteps: JsonValue[],
  sourceSha256?: string,
): void {
  assertOnlyKeys(
    evidence,
    [
      "schema",
      "kind",
      "status",
      "sourceSha256Before",
      "sourceSha256After",
      "preFrame",
      "postFrame",
      "target",
      "state",
      "steps",
      "delivery",
      "links",
    ],
    "all-TOC operation evidence",
  );
  if (evidence.status !== "observed")
    throw new Error("All-TOC operation evidence must be observed");
  const destinations = ["#a", "#b", "#c"];
  const links = requireJsonArray(evidence.links, "navigation link trace");
  if (sourceSha256 === undefined || links.length !== destinations.length)
    throw new Error("All-TOC operation is missing ordered per-link capture evidence");
  const captures = new Set<string>();
  const targetNodeIds = new Set<number>();
  let previousHash = "";
  const allPointerSteps: JsonValue[] = [];
  for (const [index, value] of links.entries()) {
    const checked = assertNavigationLink(value, destinations[index], previousHash, sourceSha256);
    if (targetNodeIds.has(checked.targetNodeId))
      throw new Error("TOC link traces reused an actual target node");
    targetNodeIds.add(checked.targetNodeId);
    allPointerSteps.push(...checked.pointerTrace);
    if (captures.has(checked.capturePath))
      throw new Error("TOC link capture paths must be distinct physical files");
    captures.add(checked.capturePath);
    previousHash = checked.destination;
  }
  assertDetailedPointerTrace(operationSteps);
  if (stableJson(allPointerSteps) !== stableJson(operationSteps))
    throw new Error("All-TOC operation steps differ from per-link pointer traces");
}

function assertNavigationLink(
  value: JsonValue,
  destination: string | undefined,
  previousHash: string,
  sourceSha256: string | undefined,
): { destination: string; targetNodeId: number; pointerTrace: JsonValue[]; capturePath: string } {
  const link = requireJsonRecord(value, "navigation link evidence");
  assertOnlyKeys(
    link,
    [
      "destination",
      "hash",
      "scrollY",
      "capturePath",
      "captureSha256",
      "targetVisible",
      "svgPath",
      "svgSha256",
      "hashBefore",
      "hashAfter",
      "frame",
      "pointerTrace",
      "sourceSha256",
    ],
    "navigation link evidence",
  );
  if (
    destination === undefined ||
    sourceSha256 === undefined ||
    link.destination !== destination ||
    link.hash !== destination ||
    link.hashBefore !== previousHash ||
    link.hashAfter !== destination ||
    link.sourceSha256 !== sourceSha256 ||
    link.targetVisible !== true ||
    typeof link.scrollY !== "number" ||
    !nonNegativeNumber(link.scrollY)
  )
    throw new Error("All-TOC target, source, or hash sequence differs from the catalog");
  const frame = requireJsonRecord(link.frame, "navigation destination frame");
  assertOnlyKeys(frame, ["generation", "contentHeight", "scrollY"], "navigation frame");
  if (
    !positiveInteger(frame.generation) ||
    !positiveNumber(frame.contentHeight) ||
    !nonNegativeNumber(frame.scrollY) ||
    frame.scrollY !== link.scrollY
  )
    throw new Error("All-TOC destination frame is incomplete or inconsistent");
  const pointerTrace = requireJsonArray(link.pointerTrace, "navigation link pointer trace");
  if (pointerTrace.length !== 3) throw new Error("Each TOC link needs one actual pointer click");
  assertDetailedPointerTrace(pointerTrace);
  const finalPointer = requireJsonRecord(pointerTrace[2], "final navigation pointer step");
  const finalPointerFrame = requireJsonRecord(
    finalPointer.postFrame,
    "final navigation pointer frame",
  );
  if (
    finalPointerFrame.generation !== frame.generation ||
    finalPointerFrame.scrollY !== frame.scrollY
  )
    throw new Error("TOC screenshot frame differs from the actual final pointer frame");
  const pointerTarget = requireJsonRecord(pointerTrace[0], "navigation pointer target");
  const targetNodeId = positiveInteger(pointerTarget.targetNodeId)
    ? pointerTarget.targetNodeId
    : undefined;
  if (targetNodeId === undefined) throw new Error("TOC pointer target node is invalid");
  const capturePathValue = requireText(link.capturePath, "TOC capture path");
  if (!path.isAbsolute(capturePathValue)) throw new Error("TOC link capture path must be absolute");
  const capturePath = path.resolve(capturePathValue);
  if (
    !fs.existsSync(capturePath) ||
    fs.lstatSync(capturePath).isSymbolicLink() ||
    !fs.lstatSync(capturePath).isFile()
  )
    throw new Error("TOC link capture path is not a physical file");
  const captureSha256 = requireSha(link.captureSha256, "TOC capture SHA");
  if (sha256File(capturePath) !== captureSha256)
    throw new Error("TOC link capture file digest mismatch");
  return { destination, targetNodeId, pointerTrace, capturePath };
}
