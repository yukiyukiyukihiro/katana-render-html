import type { Page } from "playwright";
import { applyEventsInteraction } from "./dynamic-events";
import type { JsonValue } from "./dynamic-state";
import type { CatalogCase } from "./feature-catalog";
import { applyChromeOperation } from "./visual-state-fidelity-input";
import type { InputStateOperation } from "./visual-state-fidelity-spec";

export async function performChromeCatalogOperation(
  page: Page,
  entry: CatalogCase,
  state: string,
): Promise<void> {
  if (entry.mode === "script") {
    if (entry.id === "events") await applyEventsInteraction(page);
    await waitForCatalogDynamicState(page, entry.id);
    return;
  }
  if (entry.id === "input-state") {
    await applyChromeOperation(page, state as InputStateOperation);
    return;
  }
  if (entry.id !== "navigation") return;
  const destinations =
    state === "all-toc-links"
      ? ["a", "b", "c"]
      : [state === "top" ? "a" : state === "middle" ? "b" : "c"];
  for (const destination of destinations) {
    await page.locator(`.toc-item[href="#${destination}"]`).click();
    await page.evaluate(
      () =>
        new Promise<void>((resolve) =>
          requestAnimationFrame(() => requestAnimationFrame(() => resolve())),
        ),
    );
  }
}

export async function readChromeCatalogState(page: Page, expression: string): Promise<JsonValue> {
  return (await page.evaluate((stateExpression) => {
    const script = document.createElement("script");
    script.textContent = `globalThis.__krrCatalogState = (${stateExpression});`;
    document.head.append(script);
    const value =
      (globalThis as typeof globalThis & { __krrCatalogState?: JsonValue }).__krrCatalogState ??
      null;
    delete (globalThis as typeof globalThis & { __krrCatalogState?: JsonValue }).__krrCatalogState;
    script.remove();
    return value;
  }, expression)) as JsonValue;
}

async function waitForCatalogDynamicState(page: Page, caseId: string): Promise<void> {
  await page.waitForFunction(() => document.readyState === "complete");
  if (["async", "observers", "resources"].includes(caseId)) {
    await page.waitForFunction(() => {
      const state = document.querySelector("#state")?.textContent ?? "";
      return state !== "" && state !== "initial" && state !== "waiting";
    });
  }
}

export function isCapturedCondition(value: JsonValue): boolean {
  return (
    typeof value === "object" &&
    value !== null &&
    !Array.isArray(value) &&
    value.status === "captured"
  );
}
