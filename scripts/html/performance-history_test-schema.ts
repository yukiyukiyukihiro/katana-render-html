import { expect, test } from "bun:test";
import {
  activeReference,
  type PerformanceHistory,
  parsePerformanceHistory,
} from "./performance-history";
import { activeRecord, firstRecord, fixture } from "./performance-history_test-fixtures";

test("selects the recorded historical reference without claiming current-source acceptance", () => {
  const history = fixture();
  const selected = activeReference(history);
  expect(selected.id).toBe(history.activeReferenceRecordId);
  expect(selected.referenceBuild).toMatchObject({
    schema: "krr-html-performance-reference-build-pins-v1",
    buildArtifactSchema: "krr-html-performance-build-artifact-v3",
  });
  expect(selected.reuseStatus).toContain("current-source eligibility must be verified separately");
  expect(selected.scope.candidateSamplesPerPhase).toBe(
    selected.scope.candidateConditions * selected.scope.trialsPerConditionPerPhase,
  );
});

test("rejects malformed or internally inconsistent history", () => {
  const changes: Array<(history: PerformanceHistory) => void> = [
    (history) => {
      history.records.push(structuredClone(firstRecord(history)));
    },
    (history) => {
      history.activeReferenceRecordId = "missing";
    },
    (history) => {
      firstRecord(history).sourceCommit = "not-a-commit";
    },
    (history) => {
      delete activeRecord(history).referenceBuild;
    },
    (history) => {
      const build = firstRecord(history).referenceBuild;
      if (!build) throw new Error("fixture active reference has no build pins");
      build.binarySha256 = "not-a-sha256";
    },
    (history) => {
      const build = firstRecord(history).referenceBuild;
      if (!build) throw new Error("fixture active reference has no build pins");
      Object.assign(build, { schema: "unknown-reference-build-schema" });
    },
    (history) => {
      firstRecord(history).evidence.summarySha256 = "0";
    },
    (history) => {
      firstRecord(history).scope.candidateSamplesPerPhase += 1;
    },
    (history) => {
      firstRecord(history).scope.candidateAndBaselineSamplesPerPhase += 1;
    },
    (history) => {
      firstRecord(history).scope.phaseRecords += 1;
    },
    (history) => {
      firstRecord(history).scope.candidateOnlyConditions += 1;
    },
    (history) => {
      firstRecord(history).candidatePhaseStatistics.cold_open.p95Seconds = -1;
    },
    (history) => {
      firstRecord(history).candidatePhaseStatistics.cold_open.p95Seconds = 2;
    },
    (history) => {
      firstRecord(history).candidatePhaseStatistics.cold_open.maxPeakRssBytes = 1.5;
    },
  ];
  for (const change of changes) {
    const history = fixture();
    change(history);
    expect(() => parsePerformanceHistory(history)).toThrow();
  }
  expect(() => parsePerformanceHistory({ ...fixture(), extra: true })).toThrow();
});
