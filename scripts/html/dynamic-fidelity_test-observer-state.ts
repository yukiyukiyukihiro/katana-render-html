import { describe, expect, test } from "bun:test";
import fs from "node:fs";
import { readKrrDynamicCapture } from "./dynamic-fidelity";
import { observerFixture } from "./dynamic-fidelity_test-observer-state-fixture";
import { expectUnknownCapturePreservesObservedEvidence } from "./dynamic-fidelity_test-unknown-operation";

describe("dynamic capture input binding", () => {
  test("accepts exact settled observer state without inventing a load transition", async () => {
    const { directory, reportPath, expectedLog, operationEvidence, report, expected } =
      observerFixture();
    const writeAndRead = (value: typeof report): void => {
      fs.writeFileSync(reportPath, JSON.stringify(value));
      expect(readKrrDynamicCapture(reportPath, expected).status).toBe("observed");
    };
    try {
      expect(operationEvidence.state.before).toEqual(operationEvidence.state.after);
      writeAndRead(report);

      const transitionEvidence = {
        ...operationEvidence,
        state: { before: [], after: expectedLog },
        steps: [],
        delivery: "mutation-observer",
      };
      writeAndRead({ ...report, operationEvidence: transitionEvidence });

      for (const mutation of [
        {
          operationEvidence: {
            ...operationEvidence,
            steps: [{ ...operationEvidence.steps[0], kind: "arbitrary-settled-state" }],
          },
        },
        {
          operationEvidence: {
            ...operationEvidence,
            steps: [{ ...operationEvidence.steps[0], stateBefore: ["takeRecords"] }],
          },
        },
        {
          operationEvidence: {
            ...operationEvidence,
            steps: [{ ...operationEvidence.steps[0], stateAfter: ["takeRecords"] }],
          },
        },
        {
          operationEvidence: {
            ...operationEvidence,
            steps: [operationEvidence.steps[0], operationEvidence.steps[0]],
          },
        },
        {
          operationEvidence: {
            ...operationEvidence,
            delivery: undefined,
          },
        },
        {
          operationEvidence: {
            ...operationEvidence,
            status: "unknown",
          },
        },
        {
          operationEvidence: Object.fromEntries(
            Object.entries(operationEvidence).filter(([key]) => key !== "status"),
          ),
        },
        {
          operationEvidence: {
            ...operationEvidence,
            state: { before: [], after: [] },
          },
        },
        { state: ["takeRecords"] },
        {
          operationEvidence: {
            ...operationEvidence,
            delivery: "session-load-settled",
            extra: "untyped evidence",
          },
        },
      ]) {
        fs.writeFileSync(reportPath, JSON.stringify({ ...report, ...mutation }));
        expect(() => readKrrDynamicCapture(reportPath, expected)).toThrow();
      }
      const unknownReason = "A separate capture proof is unavailable";
      const unknownReport = expectUnknownCapturePreservesObservedEvidence({
        reportPath,
        report,
        expected,
        operationEvidence,
        operationKind: "script-await-mutation-delivery",
        unknownReason,
      });

      fs.writeFileSync(
        reportPath,
        JSON.stringify({
          ...unknownReport,
          observedOperationEvidence: {
            ...operationEvidence,
            steps: [
              {
                ...operationEvidence.steps[0],
                stateAfter: ["takeRecords"],
              },
            ],
          },
        }),
      );
      expect(() => readKrrDynamicCapture(reportPath, expected)).toThrow();

      fs.writeFileSync(
        reportPath,
        JSON.stringify({
          ...report,
          operationEvidence: { ...operationEvidence, delivery: undefined },
        }),
      );
      expect(() => readKrrDynamicCapture(reportPath, expected)).toThrow();
    } finally {
      fs.rmSync(directory, { recursive: true, force: true });
    }
  });
});
