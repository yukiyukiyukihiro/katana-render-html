import path from "node:path";
import type { chromium } from "playwright";
import type { JsonValue } from "./dynamic-state";
import type { loadFeatureCatalog } from "./feature-catalog";
import { sha256File } from "./reference-capture";
import type { CatalogStage90ConditionPlan } from "./stage-score-suite";
import { executeCatalogCondition } from "./visual-state-fidelity-execution";
import { jsonRecord } from "./visual-state-fidelity-font-observation";
import type {
  ChromeFontIdentityCapture,
  ResolvedCatalogChromeExecutable,
} from "./visual-state-fidelity-font-request";
import { catalogFontIdentityCapture } from "./visual-state-fidelity-observation";
import { catalogConditionIdentityFields } from "./visual-state-fidelity-operation";

export async function captureCatalogCondition(
  browser: Awaited<ReturnType<typeof chromium.launch>>,
  catalog: ReturnType<typeof loadFeatureCatalog>,
  tuple: CatalogStage90ConditionPlan["conditions"][number],
  binary: string,
  binarySha256: string,
  outputDirectory: string,
  chromeExecutable: ResolvedCatalogChromeExecutable,
): Promise<{ condition: JsonValue; fontIdentityRequest: ChromeFontIdentityCapture }> {
  const entry = [...catalog.visualAspects, ...catalog.scriptCases].find(
    (candidate) => candidate.id === tuple.caseId,
  );
  if (!entry) throw new Error(`Missing catalog case: ${tuple.caseId}`);
  const fixtureSha = sha256File(tuple.fixturePath);
  if (fixtureSha !== tuple.sourceSha256)
    throw new Error(`Changed catalog fixture: ${tuple.conditionId}`);
  const label = tuple.conditionId.replace(/[^a-zA-Z0-9.-]+/g, "_");
  const chromePath = path.join(outputDirectory, `${label}-chrome.png`);
  const reportPath = path.join(outputDirectory, `${label}-krr.json`);
  const chromeReceiptPath = path.join(outputDirectory, `${label}-chrome-receipt.json`);
  try {
    const condition = await executeCatalogCondition(
      browser,
      entry,
      tuple,
      binary,
      binarySha256,
      fixtureSha,
      chromePath,
      reportPath,
      chromeReceiptPath,
      chromeExecutable,
    );
    const row = jsonRecord(condition, "catalog condition capture");
    return {
      condition,
      fontIdentityRequest: catalogFontIdentityCapture(row, tuple.conditionId),
    };
  } catch (error) {
    return {
      condition: {
        ...catalogConditionIdentityFields(tuple, fixtureSha, binarySha256),
        viewport: { ...tuple.viewport },
        status: "unverified",
        error: String(error),
        fontIdentityObservation: {
          status: "unknown",
          selectedFonts: [],
          unknownReasons: [String(error)],
        },
        resourceProvenance: { inventoryComplete: false, requests: [] },
      } as unknown as JsonValue,
      fontIdentityRequest: { conditionId: tuple.conditionId, selectedFonts: [], resourceFiles: [] },
    };
  }
}
