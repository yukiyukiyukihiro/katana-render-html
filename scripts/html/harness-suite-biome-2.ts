import { expect, test } from "bun:test";
import fs from "node:fs";
import path from "node:path";
import type { ExternalToolBinding } from "./harness-contract-graph";
import { sourceCode } from "./harness-contract-graph";
import { observedUnitTool } from "./harness-suite-fixture-external-tools";

test("external tool canonical query under another caller remains unresolved owned execution", () => {
  const source = fs.readFileSync(
    path.join(import.meta.dir, "../quality/owned-type-projects.ts"),
    "utf8",
  );
  const captured: ExternalToolBinding[] = [];
  const references = sourceCode(source, {
    name: "scripts/html/copied-query.ts",
    read: () => undefined,
    resolveExternalTool: observedUnitTool,
    onExternalToolBinding: (binding) => captured.push(binding),
  });
  expect(captured).toEqual([]);
  expect(references).toContain("!execute-local:../../node_modules/typescript/bin/tsc");
});
