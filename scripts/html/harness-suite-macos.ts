import { expect, test } from "bun:test";
import { macosBrowserDefinition, macosBrowserGraph } from "./harness-suite-fixture-macos";

test("macOS conditional browser recipe registers its actual config in both lanes", () => {
  const graph = macosBrowserGraph(macosBrowserDefinition, "{{MACOS_BROWSER_CONTRACT_RUN}}");
  expect(graph.local.has("scripts/html/playwright.macos.config.ts")).toBe(true);
  expect(graph.ci.has("scripts/html/playwright.macos.config.ts")).toBe(true);
  expect(graph.errors).not.toContain("unverified macOS browser conditional recipe");
});

test.each([
  [
    "platform guard",
    macosBrowserDefinition.replace('== "macos"', '!= "macos"'),
    "{{MACOS_BROWSER_CONTRACT_RUN}}",
  ],
  [
    "runner command",
    macosBrowserDefinition.replace("playwright/cli.js test", "playwright/cli.js install"),
    "{{MACOS_BROWSER_CONTRACT_RUN}}",
  ],
  [
    "config path",
    macosBrowserDefinition.replace("playwright.macos.config.ts", "other.config.ts"),
    "{{MACOS_BROWSER_CONTRACT_RUN}}",
  ],
  [
    "else branch",
    macosBrowserDefinition.replace('else { "true" }', 'else { "false" }'),
    "{{MACOS_BROWSER_CONTRACT_RUN}}",
  ],
  [
    "duplicate assignment",
    `${macosBrowserDefinition}\n${macosBrowserDefinition}`,
    "{{MACOS_BROWSER_CONTRACT_RUN}}",
  ],
  ["recipe command", macosBrowserDefinition, "{{MACOS_BROWSER_CONTRACT_RUN}} --grep anything"],
] as const)("macOS conditional browser recipe rejects %s drift", (_label, definition, body) => {
  const graph = macosBrowserGraph(definition, body);
  expect(graph.local.has("scripts/html/playwright.macos.config.ts")).toBe(false);
  expect(graph.ci.has("scripts/html/playwright.macos.config.ts")).toBe(false);
  expect(graph.errors).toContain("unverified macOS browser conditional recipe");
});
