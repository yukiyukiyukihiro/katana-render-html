import fs from "node:fs";
import path from "node:path";
import { expect, test } from "playwright/test";
import { inspectChromeCatalogBoundary } from "./chrome-catalog-boundary";
import { DYNAMIC_VIEWPORTS } from "./dynamic-state";
import {
  assertFeatureResultReportsComplete,
  loadFeatureCatalog,
  readFeatureResults,
} from "./feature-catalog";
import {
  evaluateDynamicFixture,
  passedFeatureResults,
  root,
} from "./feature-catalog_test-fixtures";

test.describe("HTML feature catalog", () => {
  test("combines authoritative visual and script reports and rejects malformed reports", () => {
    const catalog = loadFeatureCatalog();
    const complete = passedFeatureResults(catalog);
    const visualFile = path.join(root, "visual-results.json");
    const scriptFile = path.join(root, "script-results.json");
    fs.writeFileSync(visualFile, JSON.stringify(complete.slice(0, catalog.visualAspects.length)));
    fs.writeFileSync(scriptFile, JSON.stringify(complete.slice(catalog.visualAspects.length)));
    try {
      expect(readFeatureResults(visualFile)).toHaveLength(catalog.visualAspects.length);
      expect(() =>
        assertFeatureResultReportsComplete(catalog, visualFile, scriptFile),
      ).not.toThrow();
      fs.writeFileSync(scriptFile, JSON.stringify([]));
      expect(() => assertFeatureResultReportsComplete(catalog, visualFile, scriptFile)).toThrow(
        "unrun feature case",
      );
      fs.writeFileSync(scriptFile, JSON.stringify([{ caseId: "events", status: "passed" }]));
      expect(() => readFeatureResults(scriptFile)).toThrow("features");
    } finally {
      fs.unlinkSync(visualFile);
      fs.unlinkSync(scriptFile);
    }
  });

  for (const viewport of DYNAMIC_VIEWPORTS) {
    test(`evaluates every dynamic fixture in Chrome at ${viewport.width}px`, async ({
      browser,
    }) => {
      const catalog = loadFeatureCatalog();
      const page = await browser.newPage({
        viewport: { width: viewport.width, height: viewport.height },
      });
      try {
        for (const entry of catalog.scriptCases)
          await evaluateDynamicFixture(page, entry, viewport);
      } finally {
        await page.close();
      }
    });
  }

  test("checks responsive flex wrapping at each planned viewport in Chrome", async ({
    browser,
  }) => {
    const page = await browser.newPage();
    try {
      for (const viewport of DYNAMIC_VIEWPORTS) {
        await page.setViewportSize({ width: viewport.width, height: viewport.height });
        await page.goto(`file://${path.resolve(root, "aspects/layout.html")}`, {
          waitUntil: "networkidle",
        });
        const boundary = await inspectChromeCatalogBoundary(
          page,
          "layout",
          "narrow-viewport",
          viewport,
        );
        expect(boundary).toMatchObject({ width: viewport.width, wrapped: viewport.width <= 700 });
      }
    } finally {
      await page.close();
    }
  });
});
