import path from "node:path";
import type { CatalogBinaryProofRef, CatalogCurrentBuild } from "./catalog-capture-binary";
import { catalogStage90RejectionDiagnostics } from "./catalog-stage90-rejection-diagnostics";
import type { JsonValue } from "./dynamic-state";
import {
  finalizeCatalogStage90DiagnosticFontIdentity,
  finalizeCatalogStage90FontIdentity,
} from "./visual-state-fidelity-finalization";
import { jsonRecord } from "./visual-state-fidelity-font-observation";
import type {
  CatalogStage90ChromeExecutablePin,
  CatalogStage90ResumeOptions,
} from "./visual-state-fidelity-font-request";
import {
  assertCatalogCaptureAdmission,
  writeCatalogStage90Observation,
} from "./visual-state-fidelity-manifest";
import { runChromeFontIdentityProbe } from "./visual-state-fidelity-observation";
import { isCapturedCondition } from "./visual-state-fidelity-readiness";
import { captureCatalogStage90 } from "./visual-state-fidelity-selection";
import { jsonArray } from "./visual-state-fidelity-values";

export async function runCatalogStage90Captures(
  binary: string,
  planPath: string,
  outputDirectory: string,
  resume: CatalogStage90ResumeOptions | undefined,
  chromeExecutable: CatalogStage90ChromeExecutablePin | undefined,
  binaryProof: CatalogBinaryProofRef,
  currentBuild: CatalogCurrentBuild,
): Promise<JsonValue> {
  outputDirectory = path.resolve(outputDirectory);
  assertCatalogCaptureAdmission(binary, binaryProof, currentBuild);
  const capture = await captureCatalogStage90(
    binary,
    planPath,
    outputDirectory,
    resume,
    chromeExecutable,
    undefined,
  );
  const observation = writeCatalogStage90Observation(
    capture,
    binary,
    planPath,
    outputDirectory,
    binaryProof,
    currentBuild,
    "catalog-stage90-captures",
  );
  runChromeFontIdentityProbe(
    binary,
    observation.requestPath,
    observation.responsePath,
    outputDirectory,
  );
  const finalized = finalizeCatalogStage90FontIdentity(
    observation.captureManifestPath,
    path.resolve(planPath),
    observation.responsePath,
    path.join(outputDirectory, "catalog-stage90-captures.json"),
  );
  const finalizedManifest = jsonRecord(finalized, "final catalog stage90 manifest");
  const finalizedConditions = jsonArray(
    finalizedManifest.conditions,
    "final catalog stage90 conditions",
  );
  if (
    observation.conditionsWithRequest.length !== 84 ||
    finalizedConditions.some((condition) => !isCapturedCondition(condition))
  ) {
    console.error(
      JSON.stringify(
        catalogStage90RejectionDiagnostics(
          capture.plan.conditions.map((condition) => condition.conditionId),
          finalizedConditions,
        ),
      ),
    );
    throw new Error("Catalog stage90 capture has unverified conditions; acceptance remains false");
  }
  return finalized;
}

export async function runCatalogStage90DiagnosticCaptures(
  binary: string,
  planPath: string,
  outputDirectory: string,
  diagnosticConditions: readonly string[],
  chromeExecutable: CatalogStage90ChromeExecutablePin,
  binaryProof: CatalogBinaryProofRef,
  currentBuild: CatalogCurrentBuild,
): Promise<JsonValue> {
  outputDirectory = path.resolve(outputDirectory);
  assertCatalogCaptureAdmission(binary, binaryProof, currentBuild);
  const capture = await captureCatalogStage90(
    binary,
    planPath,
    outputDirectory,
    undefined,
    chromeExecutable,
    diagnosticConditions,
  );
  const observation = writeCatalogStage90Observation(
    capture,
    binary,
    planPath,
    outputDirectory,
    binaryProof,
    currentBuild,
    "catalog-stage90-diagnostic-captures",
  );
  runChromeFontIdentityProbe(
    binary,
    observation.requestPath,
    observation.responsePath,
    outputDirectory,
  );
  const finalized = finalizeCatalogStage90DiagnosticFontIdentity(
    observation.captureManifestPath,
    path.resolve(planPath),
    observation.responsePath,
    path.join(outputDirectory, "catalog-stage90-diagnostic-captures.json"),
    diagnosticConditions,
  );
  return finalized;
}
