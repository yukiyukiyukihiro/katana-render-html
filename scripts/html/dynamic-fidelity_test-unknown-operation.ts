import { expect } from "bun:test";
import type { EventEmitter } from "node:events";
import fs from "node:fs";
import type { Request, Response } from "playwright";
import { readKrrDynamicCapture } from "./dynamic-fidelity";
import type { JsonValue } from "./dynamic-state";

export function unknownTimerDiagnostic(
  sourceSha256: string,
): Record<string, JsonValue> & { reason: string } {
  const state = "microtask>ready>timer";
  const reason = "Timer delivery remains unverified";
  return {
    schema: "krr-html84-operation-evidence-v1",
    kind: "script-await-timer-microtask",
    status: "unknown",
    sourceSha256Before: sourceSha256,
    sourceSha256After: sourceSha256,
    preFrame: { generation: 1, scrollY: 0 },
    postFrame: { generation: 2, scrollY: 0 },
    target: { selector: null, nodeId: 1, visible: true },
    state: { before: state, after: state },
    delivery: "session-load-settled",
    unknownReason: reason,
    reason,
    steps: [
      {
        kind: "host-time-advance",
        elapsedMs: 0,
        timerRan: false,
        microtaskCheckpoint: "runtime-advance-timers",
        stateBefore: state,
        stateAfter: state,
        fixtureStateVerified: false,
      },
    ],
  };
}

export function invalidUnknownTimerDiagnostics(
  evidence: Record<string, JsonValue>,
): Record<string, JsonValue>[] {
  const steps = evidence.steps;
  const step = Array.isArray(steps) ? steps[0] : undefined;
  if (typeof step !== "object" || step === null || Array.isArray(step))
    throw new Error("Timer diagnostic fixture is missing its step");
  return [
    { ...evidence, status: "observed" },
    { ...evidence, sourceSha256After: "c".repeat(64) },
    { ...evidence, extraEvidence: true },
    { ...evidence, steps: [] },
    {
      ...evidence,
      steps: [{ ...step, microtaskCheckpoint: "unknown" }],
    },
  ];
}

export function emitChromeResource(
  page: EventEmitter,
  input: {
    url: string;
    status?: number;
    body?: Buffer;
    bodyFailure?: boolean;
    failed?: boolean;
    pending?: boolean;
  },
): void {
  const request = { url: () => input.url, isNavigationRequest: () => false } as Request;
  page.emit("request", request);
  if (input.failed) {
    page.emit("requestfailed", request);
    return;
  }
  if (input.pending) return;
  const response = {
    request: () => request,
    status: () => input.status ?? 200,
    body: async () => {
      if (input.bodyFailure) throw new Error("body unavailable");
      return input.body ?? Buffer.alloc(0);
    },
  } as Response;
  page.emit("response", response);
  page.emit("requestfinished", request);
}

export function unknownCaptureWithObservedEvidence(input: {
  report: Record<string, JsonValue>;
  operationEvidence: Record<string, JsonValue>;
  operationKind: string;
  unknownReason: string;
}): Record<string, JsonValue> {
  return {
    ...JSON.parse(JSON.stringify(input.report)),
    status: "unknown",
    unknownReason: input.unknownReason,
    operationEvidence: {
      schema: "krr-html84-operation-evidence-v1",
      kind: input.operationKind,
      status: "unknown",
      reason: input.unknownReason,
    },
    observedOperationEvidence: input.operationEvidence,
  };
}

export function invalidOperationStatusEvidence(
  evidence: Record<string, JsonValue>,
): Record<string, JsonValue>[] {
  const withoutStatus = Object.fromEntries(
    Object.entries(evidence).filter(([key]) => key !== "status"),
  ) as Record<string, JsonValue>;
  return [{ ...evidence, status: "unknown" }, withoutStatus, { ...evidence, status: true }];
}

export function expectUnknownCapturePreservesObservedEvidence(input: {
  reportPath: string;
  report: Record<string, JsonValue>;
  expected: Parameters<typeof readKrrDynamicCapture>[1];
  operationEvidence: Record<string, JsonValue>;
  operationKind: string;
  unknownReason: string;
}): Record<string, JsonValue> {
  const report = unknownCaptureWithObservedEvidence(input);
  fs.writeFileSync(input.reportPath, JSON.stringify(report));
  const capture = readKrrDynamicCapture(input.reportPath, input.expected);
  expect(capture.status).toBe("unknown");
  if (capture.status === "unknown")
    expect(capture.observedOperationEvidence).toEqual(input.operationEvidence);
  return report;
}
