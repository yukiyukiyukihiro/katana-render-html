import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  type PerformanceHistory,
  type PerformanceHistoryRecord,
  readPerformanceHistory,
} from "./performance-history";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

function fixture(): PerformanceHistory {
  return structuredClone(readPerformanceHistory(root));
}

function firstRecord(history: PerformanceHistory): PerformanceHistoryRecord {
  const first = history.records[0];
  if (!first) throw new Error("fixture has no records");
  return first;
}

function activeRecord(history: PerformanceHistory): PerformanceHistoryRecord {
  const active = history.records.find((record) => record.id === history.activeReferenceRecordId);
  if (!active) throw new Error("fixture has no active record");
  return active;
}

function validMemoryPolicy(
  record: PerformanceHistoryRecord,
): NonNullable<PerformanceHistoryRecord["memoryPolicy"]> {
  return {
    version: "html-memory-v2",
    policySha256: "a".repeat(64),
    retentionEvidenceSha256: "b".repeat(64),
    candidateConditions: record.scope.candidateConditions,
    acceptedConditions: record.scope.candidateConditions,
    warmupCycles: 5,
    measuredCycles: 25,
  };
}

function validMemoryPolicyV3(
  record: PerformanceHistoryRecord,
): NonNullable<PerformanceHistoryRecord["memoryPolicy"]> {
  return {
    version: "html-memory-v3",
    policySha256: "c".repeat(64),
    retentionEvidenceSha256: "d".repeat(64),
    candidateConditions: record.scope.candidateConditions,
    acceptedConditions: record.scope.candidateConditions,
    warmupCycles: 5,
    measuredCycles: 25,
  };
}

function addV2Record(history: PerformanceHistory): PerformanceHistoryRecord {
  history.schema = "krr-html-performance-history-v2";
  const record = structuredClone(firstRecord(history));
  record.id = "html-memory-v2-record";
  record.memoryPolicy = validMemoryPolicy(record);
  history.records.push(record);
  return record;
}

function validMemoryPolicyV4(
  _record: PerformanceHistoryRecord,
): NonNullable<PerformanceHistoryRecord["memoryPolicy"]> {
  return {
    version: "html-memory-v4",
    policySha256: "e".repeat(64),
    retentionEvidenceSha256: "f".repeat(64),
    candidateConditions: 84,
    acceptedConditions: 84,
    warmupCycles: 5,
    measuredCycles: 25,
  };
}

function addV3Record(history: PerformanceHistory): PerformanceHistoryRecord {
  history.schema = "krr-html-performance-history-v2";
  const record = structuredClone(firstRecord(history));
  record.id = "html-memory-v3-record";
  record.memoryPolicy = validMemoryPolicyV3(record);
  history.records.push(record);
  return record;
}

export {
  activeRecord,
  addV2Record,
  addV3Record,
  firstRecord,
  fixture,
  root,
  validMemoryPolicy,
  validMemoryPolicyV3,
  validMemoryPolicyV4,
};
