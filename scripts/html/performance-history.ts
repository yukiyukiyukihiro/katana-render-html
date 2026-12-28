import fs from "node:fs";
import path from "node:path";
import {
  type PerformanceHistory,
  type PerformanceHistoryRecord,
  performanceHistorySchema,
} from "./performance-history-schema";

export {
  type PerformanceHistory,
  type PerformanceHistoryRecord,
  performanceHistorySchema,
} from "./performance-history-schema";

function selectReference(history: PerformanceHistory): PerformanceHistoryRecord {
  const active = history.records.find((entry) => entry.id === history.activeReferenceRecordId);
  if (!active) throw new Error("active reference is missing");
  if (!active.referenceBuild) throw new Error("active reference build pins are missing");
  const acceptance = active.measuredAcceptance;
  if (
    acceptance.verifierExitCode !== 0 ||
    !acceptance.performanceNonregression ||
    acceptance.htmlMinimumScore < acceptance.htmlScoreThreshold ||
    acceptance.outputFontIdentityEquivalence !== "established" ||
    Object.values(active.candidatePhaseStatistics).some((entry) => entry.maxSampleSeconds >= 3)
  ) {
    throw new Error("active reference did not pass recorded acceptance");
  }
  return active;
}

/* WHY: 記録の整合性は元Bundleの真正性や現HEADの受入を証明しない。 */
export function parsePerformanceHistory(value: unknown): PerformanceHistory {
  const history = performanceHistorySchema.parse(value);
  selectReference(history);
  return history;
}

export function readPerformanceHistory(root: string): PerformanceHistory {
  const file = path.join(root, "docs/performance/html-performance-history.json");
  const value: unknown = JSON.parse(fs.readFileSync(file, "utf8"));
  return parsePerformanceHistory(value);
}

export function activeReference(history: PerformanceHistory): PerformanceHistoryRecord {
  const validated = performanceHistorySchema.parse(history);
  return selectReference(validated);
}
