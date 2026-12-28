import { expect, test } from "bun:test";
import { executionGraph, sourceCode } from "./harness-contract-graph";
import { fixture } from "./harness-suite-fixture-snapshot";

test("Playwright Test boundary returns only owned runner inputs", () => {
  const references = sourceCode(
    'Bun.spawnSync(["node", "node_modules/playwright/cli.js", "test", "--config", "scripts/html/playwright.config.ts"]);',
  );
  expect(references).toEqual([
    "!execute-local:scripts/html/playwright.config.ts",
    "!execute-local:scripts/html/feature-catalog_test.ts",
    "!execute-local:scripts/html/chrome_badge_metrics_test.ts",
    "!execute-local:scripts/html/writing_mode_geometry_browser_test.ts",
    "!execute-local:scripts/html/reference-capture_browser_test.ts",
  ]);
});

test("root Just recipe registers the exact Playwright runner inputs", () => {
  const snapshot = fixture();
  const prior = snapshot.read;
  snapshot.read = (name) =>
    name === "Justfile"
      ? (prior(name) ?? "").replace(
          "bun scripts/html/main.ts --output tmp/report.json",
          "node node_modules/playwright/cli.js test --config scripts/html/playwright.config.ts",
        )
      : prior(name);
  snapshot.graph = executionGraph(snapshot.policy, snapshot.read, {}, new Set());
  expect(snapshot.graph.local).toEqual(
    new Set([
      "scripts/html/playwright.config.ts",
      "scripts/html/feature-catalog_test.ts",
      "scripts/html/chrome_badge_metrics_test.ts",
      "scripts/html/writing_mode_geometry_browser_test.ts",
      "scripts/html/reference-capture_browser_test.ts",
    ]),
  );
  expect(snapshot.graph.errors).not.toContain("unresolved/external code: !unresolved-executable");
});
