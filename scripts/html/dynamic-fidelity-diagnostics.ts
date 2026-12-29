import type { KrrDynamicCapture } from "./dynamic-fidelity-capture-types";
import {
  readUnknownMeasurements,
  requireUnknownOperationEvidence,
} from "./dynamic-fidelity-evidence";
import { readOptionalCapture } from "./dynamic-fidelity-geometry";
import { requireJsonRecord } from "./dynamic-fidelity-pointer";
import {
  isSettledDiagnosticOperation,
  requireDiagnosticState,
  requireDiagnosticSteps,
  requireDiagnosticTarget,
} from "./dynamic-fidelity-steps";
import { assertOnlyKeys, requireText } from "./dynamic-fidelity-values";
import type { DynamicViewport, JsonValue } from "./dynamic-state";

export function assertDynamicCaptureIdentity(
  report: Record<string, JsonValue>,
  expected: {
    conditionId: string;
    caseId: string;
    state: string;
    operationKind: string;
    nonce: string;
    sourceSha256: string;
    binarySha256: string;
    viewport: DynamicViewport & { scale: number };
    targetSelector?: string;
  },
): void {
  if (
    report.schema !== "krr-html84-raw-condition-v1" ||
    report.executionNonce !== expected.nonce ||
    report.conditionId !== expected.conditionId ||
    report.caseId !== expected.caseId ||
    report.boundaryState !== expected.state ||
    report.operationKind !== expected.operationKind ||
    report.htmlSha256 !== expected.sourceSha256 ||
    report.binarySha256 !== expected.binarySha256
  ) {
    throw new Error(`Catalog capture identity mismatch: ${expected.conditionId}`);
  }
}

export function readUnknownCatalogCapture(
  report: Record<string, JsonValue>,
  expected: {
    conditionId: string;
    caseId: string;
    state: string;
    operationKind: string;
    nonce: string;
    sourceSha256: string;
    binarySha256: string;
    viewport: DynamicViewport & { scale: number };
    targetSelector?: string;
  },
): KrrDynamicCapture {
  const reason = requireText(report.unknownReason, "unknown reason");
  const evidence = requireUnknownOperationEvidence(report, expected, reason);
  const diagnostic = readUnknownDiagnosticOperationEvidence(report, expected);
  const measurements = readUnknownMeasurements(report, expected);
  const capture = readOptionalCapture(report, expected.conditionId);
  const stateValue = report.state;
  return {
    schema: "krr-html84-raw-condition-v1",
    status: "unknown",
    conditionId: expected.conditionId,
    caseId: expected.caseId,
    state: expected.state,
    operationKind: expected.operationKind,
    executionNonce: expected.nonce,
    htmlSha256: expected.sourceSha256,
    binarySha256: expected.binarySha256,
    viewport: { ...expected.viewport },
    operationEvidence: evidence,
    ...(diagnostic ? { diagnosticOperationEvidence: diagnostic } : {}),
    ...measurements,
    unknownReason: reason,
    ...(stateValue === undefined ? {} : { stateValue }),
    ...(capture ?? {}),
  };
}

function readUnknownDiagnosticOperationEvidence(
  report: Record<string, JsonValue>,
  expected: {
    operationKind: string;
    sourceSha256: string;
  },
): Record<string, JsonValue> | undefined {
  if (report.diagnosticOperationEvidence === undefined) return undefined;
  const evidence = requireJsonRecord(
    report.diagnosticOperationEvidence,
    "unknown diagnostic operation evidence",
  );
  assertUnknownDiagnosticIdentity(evidence, expected);
  requireJsonRecord(evidence.preFrame, "diagnostic pre-frame");
  requireJsonRecord(evidence.postFrame, "diagnostic post-frame");
  requireDiagnosticTarget(evidence.target);
  requireDiagnosticState(evidence.state);
  requireDiagnosticSteps(evidence.kind, evidence.steps);
  requireText(evidence.delivery, "diagnostic delivery");
  return evidence;
}

function assertUnknownDiagnosticIdentity(
  evidence: Record<string, JsonValue>,
  expected: { operationKind: string; sourceSha256: string },
): void {
  assertOnlyKeys(
    evidence,
    [
      "schema",
      "kind",
      "status",
      "sourceSha256Before",
      "sourceSha256After",
      "preFrame",
      "postFrame",
      "target",
      "state",
      "steps",
      "delivery",
      "unknownReason",
      "reason",
    ],
    "unknown diagnostic operation evidence",
  );
  if (
    evidence.schema !== "krr-html84-operation-evidence-v1" ||
    evidence.kind !== expected.operationKind ||
    !isSettledDiagnosticOperation(evidence.kind) ||
    evidence.status !== "unknown" ||
    evidence.sourceSha256Before !== expected.sourceSha256 ||
    evidence.sourceSha256After !== expected.sourceSha256 ||
    evidence.reason !== evidence.unknownReason
  )
    throw new Error("Unknown diagnostic operation evidence identity mismatch");
  requireText(evidence.unknownReason, "diagnostic unknown reason");
}
