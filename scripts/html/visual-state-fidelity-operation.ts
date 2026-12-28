import path from "node:path";
import type { chromium } from "playwright";
import { inspectChromeCatalogBoundary } from "./chrome-catalog-boundary";
import type { DynamicViewport } from "./dynamic-fidelity";
import { type JsonValue, specForDynamicCase } from "./dynamic-state";
import type { CatalogCase } from "./feature-catalog";
import type { CatalogStage90ConditionPlan } from "./stage-score-suite";
import type { ChromeFontObservation } from "./visual-state-fidelity-font-request";
import {
  awaitChromeFontsReady,
  type ChromeFontReadiness,
  captureChromePlatformFonts,
} from "./visual-state-fidelity-font-trace";
import {
  performChromeCatalogOperation,
  readChromeCatalogState,
} from "./visual-state-fidelity-readiness";
import {
  ChromeResourceBodyCollector,
  type ChromeResourceProvenance,
} from "./visual-state-fidelity-resources";
import { STATE_EXPRESSION, type VisualStateSpec } from "./visual-state-fidelity-spec";
import { VISUAL_STATE_SPECS } from "./visual-state-fidelity-states";

export function catalogConditionIdentityFields(
  tuple: CatalogStage90ConditionPlan["conditions"][number],
  sourceSha256: string,
  binarySha256: string,
): Record<string, JsonValue> {
  return {
    conditionId: tuple.conditionId,
    caseId: tuple.caseId,
    state: tuple.state,
    operationKind: tuple.operationKind,
    ...(tuple.targetSelector ? { targetSelector: tuple.targetSelector } : {}),
    sourceSha256,
    binarySha256,
  };
}

export function catalogOperationSpec(entry: CatalogCase, state: string): VisualStateSpec {
  if (entry.mode === "visual") return visualCatalogOperationSpec(entry, state);
  const dynamic = specForDynamicCase(entry.id);
  const operationKind: Partial<Record<string, string>> = {
    "dynamic-dom": "script-load-observe",
    events: "script-real-events",
    async: "script-await-timer-microtask",
    observers: "script-await-mutation-delivery",
    resources: "script-await-resource-font",
  };
  return {
    caseId: entry.id,
    state,
    operationKind: operationKind[entry.id] ?? "",
    expression: dynamic.expression,
  };
}

function visualCatalogOperationSpec(entry: CatalogCase, state: string): VisualStateSpec {
  const spec = VISUAL_STATE_SPECS.find(
    (candidate) => candidate.caseId === entry.id && candidate.state === state,
  );
  if (!spec) throw new Error(`Missing visual state definition: ${entry.id}/${state}`);
  if (entry.id === "input-state") return { ...spec, expression: STATE_EXPRESSION };
  if (entry.id === "navigation") return navigationCatalogOperationSpec(spec, state);
  return spec;
}

function navigationCatalogOperationSpec(spec: VisualStateSpec, state: string): VisualStateSpec {
  if (state === "all-toc-links") {
    return {
      ...spec,
      expression: `({links:[...document.querySelectorAll('.toc-item[href^="#"]')].map(a=>({hash:a.hash,text:a.textContent,target:document.querySelector(a.hash)?.textContent||""}))})`,
    };
  }
  const destination = state === "top" ? "a" : state === "middle" ? "b" : "c";
  return {
    ...spec,
    expression: `({hash:location.hash,target:document.querySelector(location.hash)?.textContent||"",destination:${JSON.stringify(destination)}})`,
  };
}

export async function captureChromeCatalogCondition(
  browser: Awaited<ReturnType<typeof chromium.launch>>,
  entry: CatalogCase,
  state: string,
  output: string,
  viewport: DynamicViewport & { scale: number },
  conditionId: string,
  sourceSha256: string,
): Promise<{
  state: JsonValue;
  boundary: JsonValue;
  resourceProvenance: ChromeResourceProvenance;
  fontIdentityObservation: ChromeFontObservation;
  fontReadiness: ChromeFontReadiness;
}> {
  const page = await browser.newPage({
    viewport: { width: viewport.width, height: viewport.height },
    deviceScaleFactor: viewport.scale,
  });
  const resources = new ChromeResourceBodyCollector(page, conditionId, sourceSha256, output);
  try {
    const fixture = path.resolve("tests/fixtures/html", entry.fixture);
    await page.goto(`file://${fixture}`, { waitUntil: "networkidle" });
    await performChromeCatalogOperation(page, entry, state);
    const fontReadiness = await awaitChromeFontsReady(page);
    const fontIdentityObservation = await captureChromePlatformFonts(page);
    const spec = catalogOperationSpec(entry, state);
    const actualState = await readChromeCatalogState(page, spec.expression);
    const boundary = await inspectChromeCatalogBoundary(page, entry.id, state, viewport);
    await page.screenshot({ path: output, fullPage: false });
    const resourceUrls = await page.evaluate(() =>
      performance.getEntriesByType("resource").map((entry) => entry.name),
    );
    const resourceProvenance = await resources.finish(resourceUrls);
    return {
      state: actualState as JsonValue,
      boundary,
      resourceProvenance,
      fontIdentityObservation,
      fontReadiness,
    };
  } finally {
    await page.close();
  }
}
