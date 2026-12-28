import { describe, expect, test } from "bun:test";
import { normalizeClassicFactsTestCommands } from "./harness-contract-graph";
import { assetCommands } from "./harness-suite-fixture-assets";

describe("fixed native artifact and Python collector bindings", () => {
  test("normalizes only the actual canonical Classic final test registration", () => {
    const normalized = normalizeClassicFactsTestCommands(assetCommands);
    expect(normalized).toBeDefined();
    expect(normalized?.join("\n")).not.toContain("runtime-unused-rust-classic_test.ts");
    expect(normalized?.join("\n")).toContain("runtime-unused-native-width-hash_test.ts");
  });

  test.each([
    [
      "duplicate",
      "./scripts/runtime-bundles/runtime-unused-rust-classic_test.ts",
      "./scripts/runtime-bundles/runtime-unused-rust-classic_test.ts ./scripts/runtime-bundles/runtime-unused-rust-classic_test.ts",
    ],
    [
      "wrong preceding test",
      "./scripts/runtime-bundles/runtime-unused-native-width-hash_test.ts ./scripts/runtime-bundles/runtime-unused-rust-classic_test.ts",
      "unreviewed_test.ts ./scripts/runtime-bundles/runtime-unused-rust-classic_test.ts",
    ],
    ["wrong command", "bun test --path-ignore-patterns", "bun run --path-ignore-patterns"],
    [
      "extra trailing argv",
      "./scripts/runtime-bundles/runtime-unused-rust-classic_test.ts",
      "./scripts/runtime-bundles/runtime-unused-rust-classic_test.ts extra",
    ],
    [
      "noncanonical bundle command",
      "./scripts/runtime-bundles/runtime-fragment-loader_test.ts",
      "unreviewed-loader_test.ts",
    ],
  ])("Classic test registration rejects %s", (_label, before, after) => {
    expect(assetCommands.join("\n")).toContain(before);
    expect(normalizeClassicFactsTestCommands(assetCommands)).toBeDefined();
    expect(
      normalizeClassicFactsTestCommands(assetCommands.map((line) => line.replace(before, after))),
    ).toBeUndefined();
  });
});
