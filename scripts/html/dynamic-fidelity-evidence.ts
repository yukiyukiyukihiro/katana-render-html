import {
  expectedEventStateForOperation,
  expectedObserverLogForOperation,
  expectedResourceStateForOperation,
} from "./dynamic-fidelity-expected-state";
import { requireUnknownFrame, requireUnknownGeometry } from "./dynamic-fidelity-geometry";
import { assertOperationEvidence } from "./dynamic-fidelity-operation";
import { requireJsonRecord } from "./dynamic-fidelity-pointer";
import { requireFontProvenance, requireResourceProvenance } from "./dynamic-fidelity-resources";
import { assertOnlyKeys } from "./dynamic-fidelity-values";
import type { JsonValue } from "./dynamic-state";

export function requireUnknownOperationEvidence(
  report: Record<string, JsonValue>,
  expected: {
    caseId: string;
    state: string;
    operationKind: string;
    sourceSha256: string;
    conditionId: string;
  },
  reason: string,
): Record<string, JsonValue> {
  const evidence = requireJsonRecord(report.operationEvidence, "unknown operation evidence");
  assertOnlyKeys(evidence, ["schema", "kind", "status", "reason"], "unknown operation evidence");
  if (
    evidence.schema !== "krr-html84-operation-evidence-v1" ||
    evidence.kind !== expected.operationKind ||
    evidence.status !== "unknown" ||
    evidence.reason !== reason
  )
    throw new Error(`Unknown operation contract mismatch: ${expected.conditionId}`);
  const observedValue = report.observedOperationEvidence;
  if (observedValue !== undefined) {
    const observed = requireJsonRecord(observedValue, "observed operation evidence");
    assertOperationEvidence(
      expected.operationKind,
      observed,
      undefined,
      expected.sourceSha256,
      expectedObserverLogForOperation(expected),
      report.state,
      expectedEventStateForOperation(expected),
      expectedResourceStateForOperation(expected),
      expected.sourceSha256,
    );
  }
  return evidence;
}

type UnknownMeasurements = {
  frame?: { generation: number; contentHeight?: number; scrollY?: number };
  geometry?: JsonValue[];
  targetVisible?: boolean;
  resourceProvenance?: { inventoryComplete: boolean; requests: JsonValue[] };
  fontProvenance?: JsonValue[];
  observedOperationEvidence?: Record<string, JsonValue>;
};

export function readUnknownMeasurements(
  report: Record<string, JsonValue>,
  expected: {
    caseId: string;
    state: string;
    operationKind: string;
    sourceSha256: string;
    targetSelector?: string;
  },
): UnknownMeasurements {
  if (report.targetVisible !== undefined && typeof report.targetVisible !== "boolean")
    throw new Error("Unknown report target visibility is invalid");
  const observedOperationEvidence = readUnknownObservedOperationEvidence(report, expected);
  return {
    ...(report.frame === undefined ? {} : { frame: requireUnknownFrame(report.frame) }),
    ...(report.geometry === undefined ? {} : { geometry: requireUnknownGeometry(report.geometry) }),
    ...(report.targetVisible === undefined
      ? {}
      : { targetVisible: report.targetVisible as boolean }),
    ...(report.resourceProvenance === undefined
      ? {}
      : { resourceProvenance: requireResourceProvenance(report.resourceProvenance, true) }),
    ...(report.fontProvenance === undefined
      ? {}
      : { fontProvenance: requireFontProvenance(report.fontProvenance, true) }),
    ...(observedOperationEvidence ? { observedOperationEvidence } : {}),
  };
}

function readUnknownObservedOperationEvidence(
  report: Record<string, JsonValue>,
  expected: {
    caseId: string;
    state: string;
    operationKind: string;
    sourceSha256: string;
    targetSelector?: string;
  },
): Record<string, JsonValue> | undefined {
  if (report.observedOperationEvidence === undefined) return undefined;
  const evidence = requireJsonRecord(
    report.observedOperationEvidence,
    "observed operation evidence",
  );
  assertOperationEvidence(
    expected.operationKind,
    evidence,
    expected.targetSelector,
    expected.sourceSha256,
    expectedObserverLogForOperation(expected),
    report.state,
    expectedEventStateForOperation(expected),
    expectedResourceStateForOperation(expected),
    expected.sourceSha256,
  );
  return evidence;
}
