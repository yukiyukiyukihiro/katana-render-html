import path from "node:path";
import type { JsonValue } from "./dynamic-state";
import { compareImages, type ScoreReport } from "./reference-capture";

export {
  runTocProbe,
  tocBinaryFromBuildReport,
  tocBinaryPathFromBuildReport,
} from "./toc-fidelity-probe";

export interface TocEntry {
  destination: string;
  hash: string;
  scrollY: number;
  capturePath: string;
  targetVisible: boolean;
}

export interface TocComparison {
  destination: string;
  krrScrollY: number;
  chromeScrollY: number;
  score: ScoreReport;
  passed: boolean;
  outputDir: string;
  error?: string;
}

export function tocProbePath(binary: string): string {
  return path.join(
    path.dirname(binary),
    `html_toc_probe${process.platform === "win32" ? ".exe" : ""}`,
  );
}

export function validateTocEntries(value: JsonValue | TocEntry[]): TocEntry[] {
  if (!Array.isArray(value)) throw new Error("TOC report entries must be an array");
  const destinations = new Set<string>();
  return value.map((item) => {
    if (typeof item !== "object" || item === null) throw new Error("Invalid TOC entry");
    const entry = item as Record<string, JsonValue>;
    if (
      typeof entry.destination !== "string" ||
      entry.destination.length === 0 ||
      typeof entry.hash !== "string" ||
      entry.hash !== `#${entry.destination}` ||
      typeof entry.scrollY !== "number" ||
      !Number.isFinite(entry.scrollY) ||
      entry.scrollY < 0 ||
      typeof entry.capturePath !== "string" ||
      entry.capturePath.length === 0 ||
      entry.targetVisible !== true
    )
      throw new Error("Invalid or invisible TOC destination");
    if (destinations.has(entry.destination)) throw new Error("Duplicate TOC destination");
    destinations.add(entry.destination);
    return {
      destination: entry.destination,
      hash: entry.hash,
      scrollY: entry.scrollY,
      capturePath: entry.capturePath,
      targetVisible: true,
    };
  });
}

export function matchTocEntries(chrome: TocEntry[], krr: TocEntry[]): void {
  if (
    chrome.length !== krr.length ||
    chrome.some(
      (entry, index) =>
        entry.destination !== krr[index]?.destination || entry.hash !== krr[index]?.hash,
    )
  ) {
    throw new Error("KRR and Chrome TOC destination coverage differs");
  }
}

export function compareTocCaptures(
  chrome: TocEntry[],
  krr: TocEntry[],
  minScore: number,
): TocComparison[] {
  matchTocEntries(chrome, krr);
  return chrome.map((reference, index) => {
    const actual = krr[index];
    if (!actual) throw new Error("Missing KRR TOC capture");
    const score = compareImages(reference.capturePath, actual.capturePath, minScore);
    const scrollMatches = Math.abs(actual.scrollY - reference.scrollY) < 0.01;
    const passed = score.passed && scrollMatches;
    return {
      destination: reference.destination,
      krrScrollY: actual.scrollY,
      chromeScrollY: reference.scrollY,
      score,
      passed,
      outputDir: path.dirname(actual.capturePath),
      ...(passed
        ? {}
        : {
            error: `TOC ${reference.destination}: score=${score.score}, scroll=${actual.scrollY}/${reference.scrollY}`,
          }),
    };
  });
}
