import { describe, expect, test } from "bun:test";
import { guardedFactsRecipeVerified } from "./harness-contract-graph";
import {
  classicFactsReferences,
  classicFactsSource,
  classicJustfile,
} from "./harness-suite-fixture-classic";

describe("fixed native artifact and Python collector bindings", () => {
  test.each([
    [
      "undefined guarded build",
      'CARGO_BUILD := "python3 " + quote(REPO_ROOT + "/scripts/build/cargo_capacity_guard.py") + " --retain-build-profile debug -- " + CARGO',
      "",
    ],
    ["unguarded build", "{{CARGO_BUILD}} build --locked", "{{CARGO}} build --locked"],
    ["compile data root", 'quote(root + "/target")', 'quote(source_root + "/target")'],
    ["wrong Classic mode", "run {{quote(root)}} classic", "run {{quote(root)}} native-width"],
    ["unquoted data root", "classic {{quote(source_root)}}", "classic {{source_root}}"],
    [
      "wrong Classic header",
      "mermaid-classic-script-facts root=REPO_ROOT source_root=REPO_ROOT:",
      "mermaid-classic-script-facts root=REPO_ROOT:",
    ],
  ])("Classic facts recipe rejects %s", (_label, before, after) => {
    expect(classicJustfile).toContain(before);
    const changed = classicJustfile.replaceAll(before, after);
    expect(classicFactsReferences()).not.toContain("!unresolved-executable");
    expect(guardedFactsRecipeVerified(changed, "mermaid-classic-script-facts")).toBe(false);
    expect(classicFactsReferences(classicFactsSource, changed)).toContain("!unresolved-executable");
  });
});
