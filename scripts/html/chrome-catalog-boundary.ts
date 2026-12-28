import type { Page } from "playwright";
import {
  inspectDecorationBoundary,
  inspectInputBoundary,
  inspectNavigationBoundary,
  inspectTableBoundary,
} from "./chrome-catalog-boundary-appearance";
import {
  inspectAsyncBoundary,
  inspectDynamicDomBoundary,
  inspectEventsBoundary,
  inspectObserversBoundary,
  inspectResourcesBoundary,
} from "./chrome-catalog-boundary-dynamic";
import { inspectLayoutBoundary, inspectTypographyBoundary } from "./chrome-catalog-boundary-layout";
import type { DynamicViewport, JsonValue } from "./dynamic-state";

export async function inspectChromeCatalogBoundary(
  page: Page,
  caseId: string,
  state: string,
  viewport: DynamicViewport,
): Promise<JsonValue> {
  const args = { state, width: viewport.width };
  switch (caseId) {
    case "typography":
      return page.evaluate(inspectTypographyBoundary, args);
    case "layout":
      return page.evaluate(inspectLayoutBoundary, args);
    case "table":
      return page.evaluate(inspectTableBoundary, args);
    case "decoration":
      return page.evaluate(inspectDecorationBoundary, args);
    case "navigation":
      return page.evaluate(inspectNavigationBoundary, args);
    case "input-state":
      return page.evaluate(inspectInputBoundary, args);
    case "dynamic-dom":
      return page.evaluate(inspectDynamicDomBoundary, args);
    case "events":
      return page.evaluate(inspectEventsBoundary, args);
    case "async":
      return page.evaluate(inspectAsyncBoundary, args);
    case "observers":
      return page.evaluate(inspectObserversBoundary, args);
    case "resources":
      return page.evaluate(inspectResourcesBoundary, args);
    default:
      throw new Error(`No Chrome boundary inspector for ${caseId}`);
  }
}
