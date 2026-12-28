import fs from "node:fs";
import path from "node:path";
import type { chromium } from "playwright";
import type { JsonValue } from "./dynamic-state";
import type { loadFeatureCatalog } from "./feature-catalog";
import {
  assertCatalogCaptureIdentity,
  type CatalogStage90ConditionPlan,
} from "./stage-score-suite";
import { captureCatalogCondition } from "./visual-state-fidelity-condition";
import { jsonRecord } from "./visual-state-fidelity-font-observation";
import type {
  ChromeFontIdentityCapture,
  ResolvedCatalogChromeExecutable,
} from "./visual-state-fidelity-font-request";
import { catalogFontIdentityCapture } from "./visual-state-fidelity-observation";
import { sha256Bytes } from "./visual-state-fidelity-resume";
import { jsonText, sameJson } from "./visual-state-fidelity-values";

export interface CatalogStage90ResumeState {
  reusableConditionIds: Set<string>;
  finalizedById: Map<string, JsonValue>;
  observationById: Map<string, JsonValue>;
  rejected?: Array<{ conditionId: string; reason: string }>;
  rejectionReason?: string;
}

export async function collectCatalogConditions(
  browser: Awaited<ReturnType<typeof chromium.launch>>,
  catalog: ReturnType<typeof loadFeatureCatalog>,
  plan: CatalogStage90ConditionPlan,
  binary: string,
  binarySha256: string,
  outputDirectory: string,
  chromeExecutable: ResolvedCatalogChromeExecutable,
  prior: CatalogStage90ResumeState | undefined,
): Promise<{ conditions: JsonValue[]; fontIdentityCaptures: ChromeFontIdentityCapture[] }> {
  const conditions: JsonValue[] = [];
  const fontIdentityCaptures: ChromeFontIdentityCapture[] = [];
  for (const tuple of plan.conditions) {
    const reused = prior?.reusableConditionIds.has(tuple.conditionId) ?? false;
    const capture = reused
      ? reusedCatalogCondition(requireResumeState(prior), tuple.conditionId, outputDirectory)
      : await captureCatalogCondition(
          browser,
          catalog,
          tuple,
          binary,
          binarySha256,
          outputDirectory,
          chromeExecutable,
        );
    assertCatalogCaptureIdentity(
      tuple,
      jsonRecord(capture.condition, "catalog condition capture"),
      binarySha256,
    );
    conditions.push(capture.condition);
    fontIdentityCaptures.push(capture.fontIdentityRequest);
  }
  return { conditions, fontIdentityCaptures };
}

function reusedCatalogCondition(
  prior: CatalogStage90ResumeState,
  conditionId: string,
  outputDirectory: string,
): { condition: JsonValue; fontIdentityRequest: ChromeFontIdentityCapture } {
  const finalizedValue = prior.finalizedById.get(conditionId);
  const observationValue = prior.observationById.get(conditionId);
  if (!finalizedValue || !observationValue)
    throw new Error(`reusable catalog condition evidence is missing: ${conditionId}`);
  const finalized = jsonRecord(finalizedValue, "prior finalized condition");
  const observation = jsonRecord(observationValue, "prior observation condition");
  assertReusableRowsMatch(finalized, observation, conditionId);
  const oldReceiptPath = jsonText(observation.chromeReceiptPath, "prior Chrome receipt path");
  const label = conditionId.replace(/[^a-zA-Z0-9.-]+/g, "_");
  const freshReceiptPath = path.join(outputDirectory, `${label}-chrome-receipt.json`);
  const freshReceiptSha256 = copyCatalogStage90Receipt(
    oldReceiptPath,
    freshReceiptPath,
    jsonText(observation.chromeReceiptSha256, "prior Chrome receipt SHA"),
  );
  const condition = {
    ...observation,
    chromeReceiptPath: freshReceiptPath,
    chromeReceiptSha256: freshReceiptSha256,
    status: "unverified",
  } as unknown as JsonValue;
  return {
    condition,
    fontIdentityRequest: catalogFontIdentityCapture(observation, conditionId),
  };
}

function requireResumeState(
  state: CatalogStage90ResumeState | undefined,
): CatalogStage90ResumeState {
  if (!state) throw new Error("catalog resume state is missing");
  return state;
}

export function copyCatalogStage90Receipt(
  sourcePath: string,
  destinationPath: string,
  expectedSha256: string,
): string {
  const bytes = fs.readFileSync(sourcePath);
  const actualSha256 = sha256Bytes(bytes);
  if (actualSha256 !== expectedSha256) throw new Error("prior Chrome receipt changed");
  fs.writeFileSync(destinationPath, bytes, { flag: "wx" });
  return actualSha256;
}

function assertReusableRowsMatch(
  finalized: Record<string, JsonValue>,
  observation: Record<string, JsonValue>,
  conditionId: string,
): void {
  for (const key of [
    "conditionId",
    "caseId",
    "state",
    "operationKind",
    "targetSelector",
    "viewport",
    "sourceSha256",
    "binarySha256",
    "chromePath",
    "chromeSha256",
    "krrReportPath",
    "krrReportSha256",
    "resourceProvenance",
    "fontIdentityObservation",
    "observerFaces",
  ])
    if (!sameJson(finalized[key] ?? null, observation[key] ?? null))
      throw new Error(`prior observation differs from finalized row: ${conditionId}`);
}
