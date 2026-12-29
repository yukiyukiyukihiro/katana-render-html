import { expect, test } from "bun:test";
import { activeReference, type PerformanceHistoryRecord } from "./performance-history";
import { outputText, runHistoryCli } from "./performance-history_test-cli-support";
import { fixture, root } from "./performance-history_test-fixtures";
import { performanceHistoryView } from "./performance-history-cli";

test("CLI displays one historical record without claiming current HEAD acceptance", () => {
  const history = fixture();
  const expected = activeReference(history);
  const importedView = performanceHistoryView(history, undefined);
  expect(importedView.record).toEqual(expected);
  expect(importedView.currentHeadAcceptance).toBe("not-established-by-this-historical-record");

  const result = runHistoryCli([]);
  expect(result.exitCode).toBe(0);
  const view = JSON.parse(outputText(result.stdout, "stdout")) as {
    schema: string;
    selection: string;
    historicalResult: boolean;
    currentHeadAcceptance: string;
    record: PerformanceHistoryRecord;
  };
  expect(view.schema).toBe("krr-html-performance-history-view-v1");
  expect(view.selection).toBe("active-reference");
  expect(view.historicalResult).toBe(true);
  expect(view.currentHeadAcceptance).toBe("not-established-by-this-historical-record");
  expect(view.record).toEqual(expected);
  expect(view.record.candidatePhaseStatistics).toEqual(expected.candidatePhaseStatistics);
  expect(view.record.evidence).toEqual(expected.evidence);

  const selected = runHistoryCli(["--root", root, "--record-id", expected.id]);
  expect(selected.exitCode).toBe(0);
  const selectedView = JSON.parse(outputText(selected.stdout, "stdout")) as {
    record: PerformanceHistoryRecord;
  };
  expect(selectedView.record.id).toBe(expected.id);
});

test("CLI rejects an unknown history record id", () => {
  const result = runHistoryCli(["--record-id", "unknown-record"]);
  expect(result.exitCode).toBe(1);
  expect(outputText(result.stdout, "stdout")).toBe("");
  expect(outputText(result.stderr, "stderr")).toContain("unknown performance history record");
});
