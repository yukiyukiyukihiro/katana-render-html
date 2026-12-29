import { describe, expect, test } from "bun:test";
import { executionGraph } from "./harness-contract-graph";
import { fixture } from "./harness-suite-fixture-snapshot";

describe("closed process API references", () => {
  test("source changes between local and CI are read again", () => {
    const snapshot = fixture();
    const prior = snapshot.read;
    let reads = 0;
    const read = (name: string): string | undefined => {
      if (name !== "scripts/html/main.ts") return prior(name);
      reads += 1;
      return reads === 1 ? 'import "./helper";' : 'import "unregistered-later-dependency";';
    };
    const graph = executionGraph(snapshot.policy, read, {}, new Set());
    expect(reads).toBe(2);
    expect(graph.errors).toContain("unknown code dependency: unregistered-later-dependency");
  });
});
