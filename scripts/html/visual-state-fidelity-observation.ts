import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { assertCatalogManifestBinaryProof } from "./catalog-capture-binary";
import { sameCatalogProducerContext } from "./catalog-capture-producer-context";
import { parseChromeObserverFontFaces } from "./chromium-observer-font-pins";
import type { JsonValue } from "./dynamic-state";
import { sha256File } from "./reference-capture";
import type { CatalogStage90ConditionPlan } from "./stage-score-suite";
import {
  jsonRecord,
  jsonResourceFiles,
  jsonSelectedFonts,
} from "./visual-state-fidelity-font-observation";
import type { ChromeFontIdentityCapture } from "./visual-state-fidelity-font-request";
import { stableJson } from "./visual-state-fidelity-states";
import { jsonArray, jsonText } from "./visual-state-fidelity-values";

export function assertObservationManifest(
  observation: Record<string, JsonValue>,
  finalized: Record<string, JsonValue>,
  plan: CatalogStage90ConditionPlan,
  planPath: string,
): void {
  assertCatalogManifestBinaryProof(observation);
  assertCatalogManifestBinaryProof(finalized);
  if (
    observation.profile !== "catalog-stage90-captures" ||
    observation.threshold !== 90 ||
    observation.acceptance !== false ||
    observation.catalogPath !== plan.catalogPath ||
    observation.catalogSha256 !== plan.catalogSha256 ||
    path.resolve(jsonText(observation.planPath, "observation plan path")) !==
      path.resolve(planPath) ||
    observation.planSha256 !== sha256File(planPath) ||
    observation.binaryPath !== finalized.binaryPath ||
    observation.binarySha256 !== finalized.binarySha256 ||
    stableJson(observation.binaryProof ?? null) !== stableJson(finalized.binaryProof ?? null) ||
    stableJson(observation.currentBuild ?? null) !== stableJson(finalized.currentBuild ?? null) ||
    observation.chromeRuntimeVersion !== finalized.chromeRuntimeVersion
  )
    throw new Error("prior catalog observation identity differs");
  if (
    !sameCatalogProducerContext(observation.producerContext, finalized.producerContext) ||
    (observation.producerContextAfter !== undefined &&
      !sameCatalogProducerContext(observation.producerContext, observation.producerContextAfter))
  )
    throw new Error("prior catalog producer context differs");
  const expected = plan.conditions.map((condition) => condition.conditionId);
  const actual = jsonArray(observation.conditions, "prior observation conditions").map((value) =>
    jsonText(jsonRecord(value, "prior observation condition").conditionId, "condition id"),
  );
  if (actual.length !== expected.length || new Set(actual).size !== actual.length)
    throw new Error("prior observation condition inventory is incomplete or duplicated");
  if (actual.some((conditionId, index) => conditionId !== expected[index]))
    throw new Error("prior observation condition order differs from the plan");
}

export function catalogFontIdentityCapture(
  row: Record<string, JsonValue>,
  conditionId: string,
): ChromeFontIdentityCapture {
  const observation = jsonRecord(row.fontIdentityObservation, "prior font observation");
  const resources = jsonRecord(row.resourceProvenance, "prior resource provenance");
  const observerFaces = parseChromeObserverFontFaces(row.observerFaces);
  return {
    conditionId,
    selectedFonts: jsonSelectedFonts(observation.selectedFonts),
    resourceFiles: jsonResourceFiles(resources.requests),
    ...(observerFaces.length > 0 && { observerFaces }),
  };
}

export function runChromeFontIdentityProbe(
  binary: string,
  requestPath: string,
  responsePath: string,
  outputDirectory: string,
): void {
  const absoluteBinary = path.resolve(binary);
  const absoluteRequest = path.resolve(requestPath);
  const absoluteResponse = path.resolve(responsePath);
  if (fs.existsSync(absoluteResponse))
    throw new Error("Chrome font identity probe output already exists");
  const args = [
    "--ignored",
    "--exact",
    "markdown::chrome_font_identity_probe_tests::chrome_font_identity_probe_cli",
    "--nocapture",
  ];
  fs.writeFileSync(
    path.join(outputDirectory, "chrome-font-identity-probe-command.json"),
    `${JSON.stringify({ binary: absoluteBinary, args, request: absoluteRequest, response: absoluteResponse }, null, 2)}\n`,
    { flag: "wx" },
  );
  const result = spawnSync(absoluteBinary, args, {
    env: {
      ...process.env,
      KRR_CHROME_FONT_IDENTITY_REQUEST: absoluteRequest,
      KRR_CHROME_FONT_IDENTITY_OUTPUT: absoluteResponse,
    },
    encoding: "buffer",
  });
  fs.writeFileSync(
    path.join(outputDirectory, "chrome-font-identity-probe.stdout.raw"),
    result.stdout ?? Buffer.alloc(0),
    { flag: "wx" },
  );
  fs.writeFileSync(
    path.join(outputDirectory, "chrome-font-identity-probe.stderr.raw"),
    result.stderr ?? Buffer.alloc(0),
    { flag: "wx" },
  );
  fs.writeFileSync(
    path.join(outputDirectory, "chrome-font-identity-probe-exit.json"),
    `${JSON.stringify({ status: result.status, signal: result.signal, error: result.error?.message ?? null }, null, 2)}\n`,
    { flag: "wx" },
  );
  if (result.error)
    throw new Error(`Chrome font identity probe could not start: ${result.error.message}`);
  if (result.status !== 0)
    throw new Error(`Chrome font identity probe exited unsuccessfully: ${String(result.status)}`);
}
