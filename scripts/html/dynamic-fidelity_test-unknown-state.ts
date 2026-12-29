import { describe, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { EventEmitter } from "node:events";
import fs from "node:fs";
import path from "node:path";
import type { Page } from "playwright";
import { readKrrDynamicCapture } from "./dynamic-fidelity";
import { withDynamicFixture } from "./dynamic-fidelity_test-catalog";
import { strictCatalogCaptureReport } from "./dynamic-fidelity_test-catalog-report";
import {
  emitChromeResource,
  invalidUnknownTimerDiagnostics,
  unknownTimerDiagnostic,
} from "./dynamic-fidelity_test-unknown-operation";
import type { JsonValue } from "./dynamic-state";
import { sha256File } from "./reference-capture";
import {
  ChromeResourceBodyCollector,
  type ChromeResourceProvenance,
} from "./visual-state-fidelity";

describe("dynamic capture input binding", () => {
  test("retains unknown timer diagnostics without promoting matching state", async () => {
    await withDynamicFixture(async (_fixture, directory) => {
      const fixture = path.resolve("tests/fixtures/html/aspects/script-async.html");
      const sourceSha256 = sha256File(fixture);
      const reportPath = path.join(directory, "unknown-timer-report.json");
      const diagnostic = unknownTimerDiagnostic(sourceSha256);
      const { report, expected } = strictCatalogCaptureReport({
        directory,
        fixture,
        caseId: "async",
        boundaryState: "expected-state",
        operationKind: "script-await-timer-microtask",
        targetSelector: "button",
        state: "microtask>ready>timer",
        operationEvidence: {
          schema: "krr-html84-operation-evidence-v1",
          kind: "script-await-timer-microtask",
          status: "unknown",
          reason: diagnostic.reason,
        },
      });
      report.status = "unknown";
      report.unknownReason = diagnostic.reason;
      report.diagnosticOperationEvidence = diagnostic;
      fs.writeFileSync(reportPath, JSON.stringify(report));
      const capture = readKrrDynamicCapture(reportPath, expected);
      expect(capture.status).toBe("unknown");
      if (capture.status === "unknown") {
        expect(capture.stateValue).toBe("microtask>ready>timer");
        expect(capture.diagnosticOperationEvidence).toEqual(diagnostic);
      }
      for (const invalid of invalidUnknownTimerDiagnostics(diagnostic)) {
        fs.writeFileSync(
          reportPath,
          JSON.stringify({ ...report, diagnosticOperationEvidence: invalid }),
        );
        expect(() => readKrrDynamicCapture(reportPath, expected)).toThrow();
      }
    });
  });

  test("binds response bytes to an unknown source-pinned condition without hiding failures", async () => {
    await withDynamicFixture(async (_original, directory) => {
      const sourceSha256 = sha256File(_original);
      const successfulUrl = "file:///fixture/resource.js";
      const actualBytes = Buffer.from("observed response body bytes");
      const collectScenario = async (
        conditionId: string,
        request: Parameters<typeof emitChromeResource>[1],
      ): Promise<ChromeResourceProvenance> => {
        const page = new EventEmitter();
        const collector = new ChromeResourceBodyCollector(
          page as unknown as Page,
          conditionId,
          sourceSha256,
          path.join(directory, `${conditionId.replaceAll("/", "-")}.png`),
        );
        emitChromeResource(page, request);
        return collector.finish([request.url]);
      };
      const conditionId = "resources/success/1280x900@1";
      const resources = await collectScenario(conditionId, {
        url: successfulUrl,
        body: actualBytes,
      });
      expect(resources.inventoryComplete).toBe(true);
      expect(resources.requests).toHaveLength(1);
      const [resource] = resources.requests;
      expect(resource?.url).toBe(successfulUrl);
      expect(resource && fs.readFileSync(resource.bodyPath)).toEqual(actualBytes);
      expect(resource && sha256File(resource.bodyPath)).toBe(resource?.bytesSha256);
      expect(resource?.bodyPath).toContain(
        `${conditionId.replace(/[^a-zA-Z0-9.-]+/g, "_")}-resources-${sourceSha256}`,
      );

      const collisionCondition = "resources/output-collision/1280x900@1";
      const collisionDirectory = path.join(
        directory,
        `${collisionCondition.replace(/[^a-zA-Z0-9.-]+/g, "_")}-resources-${sourceSha256}`,
      );
      fs.mkdirSync(collisionDirectory);
      const bodySha256 = createHash("sha256").update(actualBytes).digest("hex");
      const collisionPath = path.join(collisionDirectory, `0000-${bodySha256}.body`);
      fs.writeFileSync(collisionPath, "preserve existing bytes");
      await expect(
        collectScenario(collisionCondition, { url: successfulUrl, body: actualBytes }),
      ).rejects.toThrow();
      expect(fs.readFileSync(collisionPath, "utf8")).toBe("preserve existing bytes");

      const incompleteScenarios: Array<{
        url: string;
        status?: number;
        bodyFailure?: boolean;
        failed?: boolean;
        pending?: boolean;
      }> = [
        { url: "file:///fixture/missing.svg", status: 404 },
        { url: "file:///fixture/body-unavailable.css", bodyFailure: true },
        { url: "file:///fixture/pending.png", pending: true },
        { url: "file:///fixture/failed.js", failed: true },
      ];
      let incompleteResources: ChromeResourceProvenance | undefined;
      for (const [index, scenario] of incompleteScenarios.entries()) {
        const observed = await collectScenario(`resources/failure-${index}/1280x900@1`, scenario);
        expect(observed.inventoryComplete).toBe(false);
        expect(observed.requests).toHaveLength(0);
        if (scenario.bodyFailure) incompleteResources = observed;
      }

      const { report, expected } = strictCatalogCaptureReport({
        directory,
        fixture: _original,
        caseId: "resources",
        boundaryState: "expected-state",
        operationKind: "script-load-observe",
        targetSelector: "#state",
        state: { loaded: true },
        operationEvidence: { kind: "script-load-observe", executed: true },
      });
      if (!incompleteResources) throw new Error("body failure scenario was not observed");
      report.resourceProvenance = incompleteResources as unknown as JsonValue;
      report.fontProvenance = [];
      const unknownReason = "Chrome selected font identity remains unknown";
      const unknown = {
        ...report,
        status: "unknown",
        unknownReason,
        operationEvidence: {
          schema: "krr-html84-operation-evidence-v1",
          kind: "script-load-observe",
          status: "unknown",
          reason: unknownReason,
        },
      };
      const reportPath = path.join(directory, "resource-condition-unknown.json");
      fs.writeFileSync(reportPath, JSON.stringify(unknown));
      const parsed = readKrrDynamicCapture(reportPath, expected);
      expect(parsed.status).toBe("unknown");
      if (parsed.status === "unknown") {
        expect(parsed.htmlSha256).toBe(sourceSha256);
        expect(parsed.conditionId).toBe(expected.conditionId);
        expect(JSON.stringify(parsed.resourceProvenance)).toBe(JSON.stringify(incompleteResources));
        expect(parsed.fontProvenance).toEqual([]);
      }
    });
  });
});
