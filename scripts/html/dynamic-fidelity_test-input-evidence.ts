import { describe, expect, test } from "bun:test";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { readKrrDynamicCapture } from "./dynamic-fidelity";
import { strictCatalogCaptureReport } from "./dynamic-fidelity_test-catalog-report";
import { scriptRealEventsEvidence } from "./dynamic-fidelity_test-event-report";
import type { JsonValue } from "./dynamic-state";
import { readExpectedState } from "./feature-catalog";
import { sha256File } from "./reference-capture";

describe("dynamic capture input binding", () => {
  test("accepts only exact startup-settled evidence for the pinned async fixture", () => {
    const directory = fs.mkdtempSync(path.join(os.tmpdir(), "dynamic-timer-startup-settled-"));
    const fixture = path.resolve("tests/fixtures/html/aspects/script-async.html");
    const reportPath = path.join(directory, "catalog-report.json");
    const state = readExpectedState(fixture);
    const sourceSha256 = sha256File(fixture);
    const operationEvidence = {
      schema: "krr-html84-operation-evidence-v1",
      kind: "script-await-timer-microtask",
      status: "observed",
      sourceSha256Before: sourceSha256,
      sourceSha256After: sourceSha256,
      preFrame: { generation: 1, contentHeight: 900, scrollY: 0 },
      postFrame: { generation: 1, contentHeight: 900, scrollY: 0 },
      target: { selector: "#state", nodeId: 2, visible: true },
      state: { before: state, after: state },
      steps: [
        {
          kind: "host-time-advance",
          elapsedMs: 0,
          timerRan: false,
          microtaskCheckpoint: "runtime-advance-timers",
          stateBefore: state,
          stateAfter: state,
          fixtureStateVerified: true,
        },
      ],
      delivery: "session-load-settled",
    };
    const { report, expected } = strictCatalogCaptureReport({
      directory,
      fixture,
      caseId: "async",
      boundaryState: "expected-state",
      operationKind: "script-await-timer-microtask",
      targetSelector: "#state",
      state,
      operationEvidence,
    });
    const malformed = (mutate: (value: Record<string, JsonValue>) => void) => {
      const value = JSON.parse(JSON.stringify(report)) as Record<string, JsonValue>;
      mutate(value);
      return value;
    };
    const evidenceOf = (value: Record<string, JsonValue>) =>
      value.operationEvidence as Record<string, JsonValue>;
    const stepOf = (value: Record<string, JsonValue>) =>
      (evidenceOf(value).steps as Record<string, JsonValue>[])[0] as Record<string, JsonValue>;
    const invalidReports = [
      malformed((value) => {
        evidenceOf(value).sourceSha256After = "0".repeat(64);
      }),
      malformed((value) => {
        evidenceOf(value).delivery = "timer-and-microtask";
      }),
      malformed((value) => {
        stepOf(value).elapsedMs = 1;
      }),
      malformed((value) => {
        stepOf(value).timerRan = true;
      }),
      malformed((value) => {
        stepOf(value).fixtureStateVerified = false;
      }),
      malformed((value) => {
        const wrongState = "microtask>ready>other";
        value.state = wrongState;
        const evidence = evidenceOf(value);
        evidence.state = { before: wrongState, after: wrongState };
        const step = stepOf(value);
        step.stateBefore = wrongState;
        step.stateAfter = wrongState;
      }),
    ];
    try {
      fs.writeFileSync(reportPath, JSON.stringify(report));
      expect(readKrrDynamicCapture(reportPath, expected).status).toBe("observed");
      for (const value of invalidReports) {
        fs.writeFileSync(reportPath, JSON.stringify(value));
        expect(() => readKrrDynamicCapture(reportPath, expected)).toThrow();
      }
    } finally {
      fs.rmSync(directory, { recursive: true, force: true });
    }
  });

  test("accepts optional actual content height on every generated event pointer frame", () => {
    const directory = fs.mkdtempSync(path.join(os.tmpdir(), "dynamic-event-content-height-"));
    const fixture = path.resolve("tests/fixtures/html/aspects/script-events.html");
    const reportPath = path.join(directory, "catalog-report.json");
    const expectedState = readExpectedState(fixture);
    const { evidence } = scriptRealEventsEvidence(fixture, expectedState, true);
    const { report, expected } = strictCatalogCaptureReport({
      directory,
      fixture,
      caseId: "events",
      boundaryState: "expected-state",
      operationKind: "script-real-events",
      targetSelector: "#field",
      state: expectedState,
      operationEvidence: evidence,
    });
    const steps = evidence.steps as Record<string, JsonValue>[];
    const pointerSteps = [...steps.slice(0, 3), ...steps.slice(6, 9)];
    const pointerFrames = pointerSteps.flatMap((step) => [step.preFrame, step.postFrame]);
    try {
      fs.writeFileSync(reportPath, JSON.stringify(report));
      expect(readKrrDynamicCapture(reportPath, expected).status).toBe("observed");
      expect(pointerFrames.length).toBe(12);
      for (const frame of pointerFrames) {
        if (typeof frame !== "object" || frame === null || Array.isArray(frame))
          throw new Error("Generated pointer frame is not an object");
        expect(frame.contentHeight).toBe(900);
      }
      for (const invalidHeight of [-1, "900", null]) {
        const mutatedEvidence = JSON.parse(JSON.stringify(evidence)) as Record<string, JsonValue>;
        const mutatedSteps = mutatedEvidence.steps as Record<string, JsonValue>[];
        const firstStep = mutatedSteps[0];
        if (firstStep === undefined) throw new Error("Generated trace has no pointer step");
        const firstFrame = firstStep.preFrame as Record<string, JsonValue>;
        firstFrame.contentHeight = invalidHeight;
        fs.writeFileSync(
          reportPath,
          JSON.stringify({ ...report, operationEvidence: mutatedEvidence }),
        );
        expect(() => readKrrDynamicCapture(reportPath, expected)).toThrow();
      }
      const extraKeyEvidence = JSON.parse(JSON.stringify(evidence)) as Record<string, JsonValue>;
      const extraKeySteps = extraKeyEvidence.steps as Record<string, JsonValue>[];
      const firstStep = extraKeySteps[0];
      if (firstStep === undefined) throw new Error("Generated trace has no pointer step");
      (firstStep.preFrame as Record<string, JsonValue>).unexpected = 1;
      fs.writeFileSync(
        reportPath,
        JSON.stringify({ ...report, operationEvidence: extraKeyEvidence }),
      );
      expect(() => readKrrDynamicCapture(reportPath, expected)).toThrow();
    } finally {
      fs.rmSync(directory, { recursive: true, force: true });
    }
  });
});
