import { expect, test } from "bun:test";
import { activeReference, parsePerformanceHistory } from "./performance-history";
import {
  addV4Record,
  addV5Record,
  addV6Record,
  addV7Record,
  expectInvalidMemoryPolicyChanges,
} from "./performance-history_test-checks";
import {
  addV2Record,
  addV3Record,
  firstRecord,
  fixture,
  validMemoryPolicy,
  validMemoryPolicyV3,
  validMemoryPolicyV4,
} from "./performance-history_test-fixtures";

test("rejects memory policy evidence in a v1 history", () => {
  const history = fixture();
  const legacy = firstRecord(history);
  delete legacy.memoryPolicy;
  history.schema = "krr-html-performance-history-v1";
  history.records = [legacy];
  history.activeReferenceRecordId = legacy.id;
  expect(parsePerformanceHistory(history)).toEqual(history);

  legacy.memoryPolicy = validMemoryPolicy(legacy);
  expect(() => parsePerformanceHistory(history)).toThrow();
});

test("accepts v2 policy evidence alongside unchanged v1 records", () => {
  const history = fixture();
  const legacy = structuredClone(firstRecord(history));
  const v2Record = addV2Record(history);

  const parsed = parsePerformanceHistory(history);
  expect(parsed.records[0]).toEqual(legacy);
  expect(v2Record.memoryPolicy).toEqual({
    version: "html-memory-v2",
    policySha256: "a".repeat(64),
    retentionEvidenceSha256: "b".repeat(64),
    candidateConditions: v2Record.scope.candidateConditions,
    acceptedConditions: v2Record.scope.candidateConditions,
    warmupCycles: 5,
    measuredCycles: 25,
  });
  expect(activeReference(parsed).id).toBe(history.activeReferenceRecordId);
});

test("accepts v3 policy evidence alongside unchanged v1 and v2 records", () => {
  const history = fixture();
  const legacy = structuredClone(firstRecord(history));
  const v2Record = addV2Record(history);
  const v3Record = addV3Record(history);

  const parsed = parsePerformanceHistory(history);
  expect(parsed.records[0]).toEqual(legacy);
  expect(v2Record.memoryPolicy?.version).toBe("html-memory-v2");
  expect(v3Record.memoryPolicy).toEqual(validMemoryPolicyV3(v3Record));
  expect(activeReference(parsed).id).toBe(history.activeReferenceRecordId);
});

test("accepts v4 evidence alongside unchanged v1, v2, and v3 records", () => {
  const history = fixture();
  const legacy = structuredClone(firstRecord(history));
  const v2Record = addV2Record(history);
  const v3Record = addV3Record(history);
  const v4Record = addV4Record(history);
  const parsed = parsePerformanceHistory(history);
  expect(parsed.records[0]).toEqual(legacy);
  expect(v2Record.memoryPolicy?.version).toBe("html-memory-v2");
  expect(v3Record.memoryPolicy?.version).toBe("html-memory-v3");
  expect(v4Record.memoryPolicy).toEqual(validMemoryPolicyV4(v4Record));
});

test("rejects malformed or incomplete v2 memory policy evidence", () => {
  expectInvalidMemoryPolicyChanges(addV2Record);
});

test("rejects malformed or incomplete v3 memory policy evidence", () => {
  expectInvalidMemoryPolicyChanges(addV3Record);
});

test("rejects malformed or incomplete v4 memory policy evidence", () => {
  expectInvalidMemoryPolicyChanges(addV4Record);
});

test("accepts v5 evidence and rejects incomplete condition coverage", () => {
  const history = fixture();
  const record = addV5Record(history);
  expect(parsePerformanceHistory(history).records.at(-1)).toEqual(record);
  expectInvalidMemoryPolicyChanges(addV5Record);
});

test("accepts v6 evidence and rejects incomplete condition coverage", () => {
  const history = fixture();
  const record = addV6Record(history);
  expect(parsePerformanceHistory(history).records.at(-1)).toEqual(record);
  expectInvalidMemoryPolicyChanges(addV6Record);
});

test("accepts v7 evidence and rejects incomplete condition coverage", () => {
  const history = fixture();
  const record = addV7Record(history);
  expect(parsePerformanceHistory(history).records.at(-1)).toEqual(record);
  expectInvalidMemoryPolicyChanges(addV7Record);
});
