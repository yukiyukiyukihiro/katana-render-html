import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import type { CatalogCaptureProducerContext } from "./catalog-capture-producer-context";
import type { JsonValue } from "./dynamic-state";
import { sha256File } from "./reference-capture";
import {
  assertCatalogStage90ConditionPlan,
  inspectCatalogRawStage90Reuse,
} from "./stage-score-suite";
import type { CatalogStage90ResumeState } from "./visual-state-fidelity-collection";
import { jsonRecord } from "./visual-state-fidelity-font-observation";
import type {
  CatalogStage90ChromeExecutablePin,
  CatalogStage90ResumeOptions,
} from "./visual-state-fidelity-font-request";
import { assertObservationManifest } from "./visual-state-fidelity-observation";
import { filterObserverReusableConditions, rejectedPlanIds } from "./visual-state-fidelity-reuse";
import { absolutePath, jsonArray, jsonText } from "./visual-state-fidelity-values";

export function sha256Bytes(bytes: Buffer): string {
  return createHash("sha256").update(bytes).digest("hex");
}

export function resolveCatalogChromeExecutable(pin: CatalogStage90ChromeExecutablePin): {
  path: string;
  sha256: string;
  fontObserver?: true;
} {
  if (
    pin.executablePath.length === 0 ||
    !path.isAbsolute(pin.executablePath) ||
    !/^[a-f0-9]{64}$/.test(pin.executableSha256)
  )
    throw new Error("catalog Chrome executable pin is incomplete");
  const pathValue = fs.realpathSync(pin.executablePath),
    sha256 = sha256File(pathValue);
  if (sha256 !== pin.executableSha256)
    throw new Error("catalog Chrome executable pin does not match the physical file");
  return { path: pathValue, sha256, ...(pin.fontObserver ? { fontObserver: true } : {}) };
}

export function readCatalogStage90Resume(
  resume: CatalogStage90ResumeOptions,
  currentPlanPath: string,
  context: {
    binaryPath: string;
    chromeExecutablePath: string;
    chromeExecutableSha256: string;
    fontObserver: boolean;
    producerContext: CatalogCaptureProducerContext;
    chromeRuntimeVersion: string;
  },
): CatalogStage90ResumeState {
  const priorManifestPath = fs.realpathSync(path.resolve(resume.finalizedManifestPath));
  const priorObservationPath = fs.realpathSync(path.resolve(resume.observationManifestPath));
  const priorManifest = jsonRecord(
    JSON.parse(fs.readFileSync(priorManifestPath, "utf8")) as JsonValue,
    "prior catalog capture manifest",
  );
  const priorPlanPath = absolutePath(priorManifest.planPath, "prior catalog plan path");
  const currentPlanRealPath = fs.realpathSync(path.resolve(currentPlanPath));
  if (sha256File(priorPlanPath) !== sha256File(currentPlanRealPath))
    return {
      reusableConditionIds: new Set(),
      finalizedById: new Map(),
      observationById: new Map(),
      rejected: rejectedPlanIds(
        currentPlanPath,
        "prior catalog plan differs from the current plan",
      ),
      rejectionReason: "prior catalog plan differs from the current plan",
    };
  const currentPlan = assertCatalogStage90ConditionPlan(
    JSON.parse(fs.readFileSync(currentPlanRealPath, "utf8")) as JsonValue,
  );
  const changedFixture = currentPlan.conditions.find(
    (condition) => sha256File(condition.fixturePath) !== condition.sourceSha256,
  );
  if (changedFixture)
    return {
      reusableConditionIds: new Set(),
      finalizedById: new Map(),
      observationById: new Map(),
      rejected: rejectedPlanIds(currentPlanPath, "current catalog fixture differs"),
      rejectionReason: `current catalog fixture differs: ${changedFixture.conditionId}`,
    };
  const reuse = inspectCatalogRawStage90Reuse(priorManifest, currentPlan as unknown as JsonValue, {
    planPath: priorPlanPath,
    binaryPath: context.binaryPath,
    chromeExecutablePath: context.chromeExecutablePath,
    chromeExecutableSha256: context.chromeExecutableSha256,
    producerContext: context.producerContext,
    chromeRuntimeVersion: context.chromeRuntimeVersion,
  });
  if (reuse.reusableConditionIds.length === 0)
    return {
      reusableConditionIds: new Set(),
      finalizedById: new Map(),
      observationById: new Map(),
      rejected: reuse.rejected,
      rejectionReason: "prior catalog captures cannot be reused",
    };
  const observation = jsonRecord(
    JSON.parse(fs.readFileSync(priorObservationPath, "utf8")) as JsonValue,
    "prior catalog observation",
  );
  assertObservationManifest(observation, priorManifest, currentPlan, priorPlanPath);
  const finalizedById = new Map(
    jsonArray(priorManifest.conditions, "prior finalized conditions").map((value) => {
      const row = jsonRecord(value, "prior finalized condition");
      return [jsonText(row.conditionId, "prior condition id"), row] as const;
    }),
  );
  const observationById = new Map(
    jsonArray(observation.conditions, "prior observation conditions").map((value) => {
      const row = jsonRecord(value, "prior observation condition");
      return [jsonText(row.conditionId, "prior observation condition id"), row] as const;
    }),
  );
  const observerReuse = context.fontObserver
    ? filterObserverReusableConditions(
        currentPlan,
        reuse.reusableConditionIds,
        finalizedById,
        observationById,
        context,
      )
    : { reusableConditionIds: reuse.reusableConditionIds, rejected: [] };
  return {
    reusableConditionIds: new Set(observerReuse.reusableConditionIds),
    finalizedById,
    observationById,
    rejected: [...reuse.rejected, ...observerReuse.rejected],
  };
}
