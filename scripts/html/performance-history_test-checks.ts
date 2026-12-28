import { expect } from "bun:test";
import {
  type PerformanceHistory,
  type PerformanceHistoryRecord,
  parsePerformanceHistory,
} from "./performance-history";
import { firstRecord, fixture, validMemoryPolicyV4 } from "./performance-history_test-fixtures";

function invalidMemoryPolicyChanges(): Array<(record: PerformanceHistoryRecord) => void> {
  return [
    (record) => {
      if (!record.memoryPolicy) throw new Error("fixture has no memory policy");
      record.memoryPolicy.policySha256 = "invalid";
    },
    (record) => {
      if (!record.memoryPolicy) throw new Error("fixture has no memory policy");
      record.memoryPolicy.candidateConditions += 1;
    },
    (record) => {
      if (!record.memoryPolicy) throw new Error("fixture has no memory policy");
      record.memoryPolicy.acceptedConditions -= 1;
    },
    (record) => {
      if (!record.memoryPolicy) throw new Error("fixture has no memory policy");
      Object.assign(record.memoryPolicy, { warmupCycles: 4 });
    },
    (record) => {
      if (!record.memoryPolicy) throw new Error("fixture has no memory policy");
      Object.assign(record.memoryPolicy, { measuredCycles: 24 });
    },
    (record) => {
      record.measuredAcceptance.performanceNonregression = false;
    },
  ];
}

function expectInvalidMemoryPolicyChanges(
  addRecord: (history: PerformanceHistory) => PerformanceHistoryRecord,
): void {
  for (const change of invalidMemoryPolicyChanges()) {
    const history = fixture();
    change(addRecord(history));
    expect(() => parsePerformanceHistory(history)).toThrow();
  }
}

function addV4Record(history: PerformanceHistory): PerformanceHistoryRecord {
  history.schema = "krr-html-performance-history-v2";
  const record = structuredClone(firstRecord(history));
  record.id = "html-memory-v4-record";
  record.memoryPolicy = validMemoryPolicyV4(record);
  history.records.push(record);
  return record;
}

function addV5Record(history: PerformanceHistory): PerformanceHistoryRecord {
  const record = addV4Record(history);
  record.id = "html-memory-v5-record";
  record.memoryPolicy = { ...validMemoryPolicyV4(record), version: "html-memory-v5" };
  return record;
}

function addV6Record(history: PerformanceHistory): PerformanceHistoryRecord {
  const record = addV4Record(history);
  record.id = "html-memory-v6-record";
  record.memoryPolicy = { ...validMemoryPolicyV4(record), version: "html-memory-v6" };
  return record;
}

function addV7Record(history: PerformanceHistory): PerformanceHistoryRecord {
  const record = addV4Record(history);
  record.id = "html-memory-v7-record";
  record.memoryPolicy = { ...validMemoryPolicyV4(record), version: "html-memory-v7" };
  return record;
}

export { addV4Record, addV5Record, addV6Record, addV7Record, expectInvalidMemoryPolicyChanges };
