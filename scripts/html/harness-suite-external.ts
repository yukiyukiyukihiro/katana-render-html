import { expect, test } from "bun:test";
import { sourceCode } from "./harness-contract-graph";
import { fixture, replaceSources } from "./harness-suite-fixture-snapshot";

test("unresolved executable retains its source while remaining rejected", () => {
  const snapshot = fixture();
  const source = 'import { spawnSync } from "node:child_process"; spawnSync(variableCommand, []);';
  replaceSources(snapshot, { "scripts/html/main.ts": source });
  expect(sourceCode(source)).toContain("!unresolved-executable");
  expect(snapshot.graph.errors).toContain("unresolved/external code: !unresolved-executable");
  expect(snapshot.graph.errors).toContain("unresolved executable source: scripts/html/main.ts");
});
