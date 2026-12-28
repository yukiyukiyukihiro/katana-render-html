import fs from "node:fs";
import path from "node:path";
import {
  type CatalogCaptureProducerContext,
  captureCatalogProducerContext,
} from "./catalog-capture-producer-context";
import type { JsonValue } from "./dynamic-state";
import { assertCatalogComplete, loadFeatureCatalog } from "./feature-catalog";
import { sha256File } from "./reference-capture";
import {
  assertCatalogStage90ConditionPlan,
  type CatalogStage90ConditionPlan,
} from "./stage-score-suite";
import type {
  CatalogStage90ChromeExecutablePin,
  CatalogStage90ResumeOptions,
  ChromeFontIdentityCapture,
} from "./visual-state-fidelity-font-request";
import { assertCatalogProducerContextStable } from "./visual-state-fidelity-identity";
import { captureCatalogStage90WithBrowser } from "./visual-state-fidelity-launch";
import { resolveCatalogChromeExecutable } from "./visual-state-fidelity-resume";

export interface CatalogStage90Capture {
  catalogSha256: string;
  binarySha256: string;
  producerContext: CatalogCaptureProducerContext;
  plan: CatalogStage90ConditionPlan;
  conditions: JsonValue[];
  fontIdentityCaptures: ChromeFontIdentityCapture[];
  producerContextAfter: CatalogCaptureProducerContext;
  chromeRuntimeVersion: string;
}

export function selectCatalogDiagnosticConditions(
  fullPlan: CatalogStage90ConditionPlan,
  conditionIds: readonly string[],
): CatalogStage90ConditionPlan {
  if (conditionIds.length === 0 || new Set(conditionIds).size !== conditionIds.length)
    throw new Error("catalog diagnostic conditions must be non-empty and unique");
  const selected = conditionIds.map((conditionId) => {
    const condition = fullPlan.conditions.find((row) => row.conditionId === conditionId);
    if (!condition) throw new Error("catalog diagnostic condition is not in the full plan");
    return condition;
  });
  return { ...fullPlan, conditions: selected };
}

export async function captureCatalogStage90(
  binary: string,
  planPath: string,
  outputDirectory: string,
  resume: CatalogStage90ResumeOptions | undefined,
  chromeExecutable: CatalogStage90ChromeExecutablePin | undefined,
  diagnosticConditions: readonly string[] | undefined,
): Promise<CatalogStage90Capture> {
  const catalog = loadFeatureCatalog();
  assertCatalogComplete(catalog);
  const fullPlan = assertCatalogStage90ConditionPlan(
    JSON.parse(fs.readFileSync(path.resolve(planPath), "utf8")) as JsonValue,
  );
  const plan = diagnosticConditions
    ? selectCatalogDiagnosticConditions(fullPlan, diagnosticConditions)
    : fullPlan;
  const binarySha256 = sha256File(binary);
  const catalogSha256 = sha256File("tests/fixtures/html/feature-catalog.json");
  if (fs.existsSync(outputDirectory))
    throw new Error("Catalog stage90 capture output directory already exists");
  fs.mkdirSync(outputDirectory);
  const producerContext = captureCatalogProducerContext(outputDirectory, "before");
  const requestedChrome = chromeExecutable
    ? resolveCatalogChromeExecutable(chromeExecutable)
    : undefined;
  const captured = await captureCatalogStage90WithBrowser(
    catalog,
    plan,
    binary,
    planPath,
    outputDirectory,
    binarySha256,
    producerContext,
    resume,
    requestedChrome,
  );
  if (sha256File(binary) !== binarySha256)
    throw new Error("Catalog probe binary changed during capture");
  if (requestedChrome !== undefined && sha256File(requestedChrome.path) !== requestedChrome.sha256)
    throw new Error("requested Chrome executable changed during capture");
  if (sha256File("tests/fixtures/html/feature-catalog.json") !== catalogSha256)
    throw new Error("Feature catalog changed during capture");
  const producerContextAfter = captureCatalogProducerContext(outputDirectory, "after");
  assertCatalogProducerContextStable(producerContext, producerContextAfter);
  return { catalogSha256, binarySha256, producerContext, plan, ...captured, producerContextAfter };
}
