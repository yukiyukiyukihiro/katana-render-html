import {
  file,
  finiteNumber,
  pointerValid,
  targetVisibility,
  text,
} from "./compare-toc-evidence-values";
import type { JsonValue } from "./dynamic-state";
import { compareImages, type ScoreReport, sha256File } from "./reference-capture";

export function entryFailures(row: ReturnType<typeof compareEntry>, destination: string): string[] {
  const failures: string[] = [];
  if (!row.scrollExact) failures.push(`${row.viewport}/${destination}:scroll`);
  if (!row.targetTopVerified) failures.push(`${row.viewport}/${destination}:targetTop`);
  if (!row.targetVisible) failures.push(`${row.viewport}/${destination}:visibility`);
  if (!row.pointerValid) failures.push(`${row.viewport}/${destination}:pointer`);
  if (row.score.rmseScore < 90 || row.score.maeScore < 90)
    failures.push(`${row.viewport}/${destination}:score90`);
  return failures;
}

function compareCaptures(
  chromePath: string,
  krrPath: string,
  scores: Map<string, ScoreReport>,
): { chromePngSha256: string; krrPngSha256: string; score: ScoreReport } {
  const chromePngSha256 = sha256File(chromePath);
  const krrPngSha256 = sha256File(krrPath);
  // WHY: 目次の複数項目が同じ画像の組を参照しても、画像差分の外部コマンドは一度で足りる。
  const key = JSON.stringify([chromePath, chromePngSha256, krrPath, krrPngSha256]);
  let score = scores.get(key);
  if (score === undefined) {
    score = compareImages(chromePath, krrPath, 99);
    if (sha256File(chromePath) !== chromePngSha256 || sha256File(krrPath) !== krrPngSha256)
      throw new Error("TOC captures changed during comparison");
    scores.set(key, score);
  }
  return { chromePngSha256, krrPngSha256, score };
}

export function compareEntry(
  width: number,
  viewport: { width: number; height: number; scale: number },
  krr: { [key: string]: JsonValue },
  entry: { [key: string]: JsonValue },
  reference: { [key: string]: JsonValue },
  destination: string,
  scores: Map<string, ScoreReport>,
): {
  viewport: string;
  destination: string;
  nonce: string;
  sourceSha256: string;
  chromePngSha256: string;
  krrPngSha256: string;
  chromeScrollY: number;
  chromeRequestedScrollY: number;
  krrScrollY: number;
  scrollExact: boolean;
  chromeTargetTop: JsonValue;
  krrTargetTop: JsonValue;
  targetTopVerified: boolean;
  targetVisible: boolean;
  pointer: JsonValue;
  pointerValid: boolean;
  score: ScoreReport;
} {
  const krrPath = file(entry.capturePath);
  const chromePath = file(reference.capturePath);
  const chromeScrollY = finiteNumber(reference.actualScrollY);
  const chromeRequestedScrollY = finiteNumber(reference.requestedScrollY);
  const krrScrollY = finiteNumber(entry.scrollY);
  if (typeof entry.targetTop !== "number" || !Number.isFinite(entry.targetTop))
    throw new Error(`missing target top: ${destination}`);
  if (!targetVisibility(entry.targetVisible, entry.targetTop, entry.targetHeight, viewport.height))
    throw new Error(`invalid target visibility: ${destination}`);
  if (!pointerValid(entry.pointer, viewport.width, viewport.height))
    throw new Error(`invalid pointer: ${destination}`);
  const captures = compareCaptures(chromePath, krrPath, scores);
  const { score } = captures;
  if (
    score.dimensions.width !== viewport.width * viewport.scale ||
    score.dimensions.height !== viewport.height * viewport.scale
  )
    throw new Error(`PNG dimensions mismatch: ${width}/${destination}`);
  return {
    viewport: `${width}x${viewport.height}@${viewport.scale}`,
    destination,
    nonce: text(krr.executionNonce),
    sourceSha256: text(krr.htmlSha256),
    ...captures,
    chromeScrollY,
    chromeRequestedScrollY,
    krrScrollY,
    scrollExact: chromeScrollY === krrScrollY,
    chromeTargetTop: finiteNumber(reference.targetTop),
    krrTargetTop: entry.targetTop,
    targetTopVerified:
      typeof entry.targetTop === "number" &&
      typeof reference.targetTop === "number" &&
      entry.targetTop === reference.targetTop,
    targetVisible: targetVisibility(
      entry.targetVisible,
      entry.targetTop,
      entry.targetHeight,
      viewport.height,
    ),
    pointer: entry.pointer ?? null,
    pointerValid: pointerValid(entry.pointer, viewport.width, viewport.height),
  };
}
