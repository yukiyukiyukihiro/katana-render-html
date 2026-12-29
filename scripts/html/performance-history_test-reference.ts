import { expect, test } from "bun:test";
import {
  activeReference,
  type PerformanceHistory,
  parsePerformanceHistory,
} from "./performance-history";
import { activeRecord, firstRecord, fixture } from "./performance-history_test-fixtures";

test("rejects a reference that does not meet its recorded acceptance", () => {
  const changes: Array<(history: PerformanceHistory) => void> = [
    (history) => {
      activeRecord(history).measuredAcceptance.verifierExitCode = 1;
    },
    (history) => {
      activeRecord(history).measuredAcceptance.performanceNonregression = false;
    },
    (history) => {
      activeRecord(history).measuredAcceptance.htmlMinimumScore = 0;
    },
    (history) => {
      activeRecord(history).measuredAcceptance.outputFontIdentityEquivalence = "not-established";
    },
    (history) => {
      activeRecord(history).candidatePhaseStatistics.cold_open.maxSampleSeconds = 3;
    },
  ];
  for (const change of changes) {
    const history = fixture();
    change(history);
    expect(() => activeReference(history)).toThrow();
  }
});

test("retains a failed historical record without selecting it", () => {
  const history = fixture();
  const failed = structuredClone(firstRecord(history));
  failed.id = "historical-failure";
  delete failed.referenceBuild;
  failed.measuredAcceptance.verifierExitCode = 1;
  failed.measuredAcceptance.performanceNonregression = false;
  history.records.push(failed);
  expect(activeReference(parsePerformanceHistory(history)).id).toBe(
    history.activeReferenceRecordId,
  );
  history.activeReferenceRecordId = failed.id;
  expect(() => parsePerformanceHistory(history)).toThrow();
});
