import fs from "node:fs";
import path from "node:path";
import {
  type CatalogCaptureProducerContext,
  catalogProducerContextChanges,
} from "./catalog-capture-producer-context";
import type { CatalogStage90ConditionPlan } from "./stage-score-suite";
import type { CatalogStage90ResumeState } from "./visual-state-fidelity-collection";

export function writeCatalogStage90ResumeReports(
  outputDirectory: string,
  plan: CatalogStage90ConditionPlan,
  prior: CatalogStage90ResumeState | undefined,
): void {
  if (prior?.rejectionReason)
    fs.writeFileSync(
      path.join(outputDirectory, "catalog-stage90-resume-rejection.json"),
      `${JSON.stringify({ reason: prior.rejectionReason }, null, 2)}\n`,
      { flag: "wx" },
    );
  if (!prior) return;
  fs.writeFileSync(
    path.join(outputDirectory, "catalog-stage90-resume-report.json"),
    `${JSON.stringify(
      {
        reusedConditionIds: [...prior.reusableConditionIds],
        recapturedConditionIds: plan.conditions
          .map((condition) => condition.conditionId)
          .filter((conditionId) => !prior.reusableConditionIds.has(conditionId)),
        rejected: prior.rejected ?? [],
        ...(prior.rejectionReason ? { rejectionReason: prior.rejectionReason } : {}),
      },
      null,
      2,
    )}\n`,
    { flag: "wx" },
  );
}

export function requireChromeRuntimeVersion(browser: { version(): string }): string {
  const version = browser.version();
  if (!version) throw new Error("Chrome runtime version is empty");
  return version;
}

export function assertCatalogProducerContextStable(
  before: CatalogCaptureProducerContext,
  after: CatalogCaptureProducerContext,
): void {
  const changes = catalogProducerContextChanges(before, after);
  if (changes.length > 0)
    throw new Error(
      `Catalog capture producer context changed during capture: ${changes.join(", ")}`,
    );
}
