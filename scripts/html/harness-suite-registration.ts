import { describe, expect, test } from "bun:test";
import { guardedFactsRecipeVerified, justRecipes } from "./harness-contract-graph";
import {
  currentErrors,
  currentOrderErrors,
  graph,
  justfile,
  moonSource,
  orderGraph,
} from "./harness-suite-fixture-registration";
import { REPOSITORY_GRAPH_TEST_TIMEOUT_MS } from "./harness-suite-fixture-timeout";

describe("finite Rust host and MathJax evidence registration", () => {
  test.each([
    [
      "prebuild",
      "capacity-admission",
      "source-static-foundation",
      "moon host bootstrap order bypass",
    ],
    ["biome", "biome", "rust-facts-host-prebuild", "moon host bootstrap order bypass"],
    [
      "final foundation",
      "source-static",
      "source-static-foundation",
      "moon host bootstrap order bypass",
    ],
    ["final biome", "source-static", "biome", "moon host bootstrap order bypass"],
    ["acquisition", "mathjax-owned-evidence", "static", "moon host evidence order bypass"],
    [
      "acquisition host",
      "mathjax-owned-evidence",
      "rust-facts-host-prebuild",
      "moon host bootstrap order bypass",
    ],
    [
      "classic generation",
      "runtime-classic-generation-evidence",
      "runtime-asset-script-preflight",
      "moon host evidence order bypass",
    ],
  ])("rejects %s as a parallel sibling or static bypass", (_label, after, before, prefix) => {
    expect(currentOrderErrors).toEqual([]);
    const changed = Bun.YAML.parse(moonSource) as { tasks: Record<string, { deps: string[] }> };
    const task = changed.tasks[after];
    if (!task) throw new Error("fixture task missing");
    task.deps = task.deps.filter((name) => name !== before);
    expect(orderGraph(JSON.stringify(changed)).errors).toContain(
      `${prefix}: ${before} -> ${after}`,
    );
  });

  test("rejects a missing unit dependency through the dependency contract", () => {
    const prefix = "moon contract invalid: ";
    expect(currentErrors.filter((error) => error.startsWith(prefix))).toEqual([]);
    const changed = Bun.YAML.parse(moonSource) as { tasks: Record<string, { deps: string[] }> };
    const task = changed.tasks["unit-test"];
    if (!task) throw new Error("fixture unit-test missing");
    task.deps = ["static"];
    const errors = orderGraph(JSON.stringify(changed)).errors.filter((error) =>
      error.startsWith(prefix),
    );
    expect(errors).toHaveLength(1);
    const diagnostic = errors[0];
    if (diagnostic === undefined) throw new Error("unit dependency diagnostic missing");
    const violations: unknown = JSON.parse(diagnostic.slice(prefix.length));
    expect(violations).toContainEqual(expect.objectContaining({ code: "custom", path: ["deps"] }));
  });

  test("foundation includes format and rejects the old host-dependent cycle", () => {
    const changed = Bun.YAML.parse(moonSource) as { tasks: Record<string, { deps: string[] }> };
    const foundation = changed.tasks["source-static-foundation"];
    if (!foundation) throw new Error("fixture foundation missing");
    foundation.deps = foundation.deps.filter((name) => name !== "fmt-check");
    expect(orderGraph(JSON.stringify(changed)).errors).toContain(
      "moon foundation leaf missing: fmt-check",
    );
    foundation.deps.push("biome");
    expect(
      orderGraph(JSON.stringify(changed)).errors.some((error) => error.includes("cycle")),
    ).toBe(true);
  });

  test.each([
    ["verify", "prepare"],
    ["/current/receipt.json", "/stale/receipt.json"],
    ["runtime-unused-check.ts --gate", "runtime-unused-check.ts"],
    ["runtime-unused-check.ts --gate", "runtime-unused-check.ts --gate --allow-unknown"],
    ["bun scripts/runtime-bundles/runtime-unused-check.ts --gate", "bun run biome"],
  ])(
    "Biome dispatch rejects %s drift",
    (before, after) => {
      const body = justRecipes(justfile).get("biome-run") ?? "";
      const changed = justfile.replace(body, body.replace(before, after));
      expect(changed).not.toBe(justfile);
      expect(graph(moonSource, changed).errors).toContain("Biome bootstrap dispatch differs");
    },
    REPOSITORY_GRAPH_TEST_TIMEOUT_MS,
  );

  test("rejects a wrapper that dispatches back into itself through Moon", () => {
    const changed = justfile.replace(
      "bun run moon exec krr:runtime-asset-script-test",
      "bun run moon exec krr:rust-facts-host-prebuild",
    );
    expect(graph(moonSource, changed).errors).toContain("runtime script Moon wrapper differs");
  });

  test.each([
    "mathjax-consumer-facts",
    "native-width-hash-facts",
    "mermaid-classic-script-facts",
  ] as const)("%s rejects hidden build, fallback, receipt, and tool drift", (recipe) => {
    expect(guardedFactsRecipeVerified(justfile, recipe)).toBe(true);
    const body = justRecipes(justfile).get(recipe) ?? "";
    for (const mutated of [
      `${body}    {{CARGO_BUILD}} build --locked -p kdr-linter --bin mathjax_consumer_facts\n`,
      body.replace(" run {{quote(root)}}", " prepare {{quote(root)}}"),
      body.replace("/current/receipt.json", "/stale/receipt.json"),
      body.replace("}} bun {{quote(root", "}} {{CARGO}} {{quote(root"),
      `${body}    bun -e 'console.log("[]")'\n`,
    ]) {
      expect(mutated).not.toBe(body);
      expect(guardedFactsRecipeVerified(justfile.replace(body, mutated), recipe)).toBe(false);
    }
  });
});
