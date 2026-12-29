import { describe, expect, test } from "bun:test";
import fs from "node:fs";
import path from "node:path";
import { checkHarnessContract } from "./harness-contract";
import { sourceCode } from "./harness-contract-graph";
import { interpolation } from "./harness-suite-fixture-eval";
import { fixture, replaceSources } from "./harness-suite-fixture-snapshot";

describe("static Node eval child dependencies", () => {
  test("inspects the real parser-generation child script and its builtin imports", () => {
    const source = fs.readFileSync(
      path.join(import.meta.dir, "../runtime-bundles/parser-body-onload-generation.test.ts"),
      "utf8",
    );
    const references = sourceCode(source);
    expect(references).toContain("!child-import:node:vm");
    expect(references).toContain("!child-import:node:fs");
    expect(references).not.toContain("!unresolved-executable");
  });

  test("routes an unknown static child import through the ordinary managed dependency check", () => {
    const snapshot = fixture();
    replaceSources(snapshot, {
      "scripts/html/main.ts":
        'import "./helper"; import { spawnSync } from "node:child_process"; const script = `require("unregistered-child")`; spawnSync("node", ["-e", script]);',
    });
    expect(checkHarnessContract(snapshot)).toContain("unknown code dependency: unregistered-child");
  });

  test.each([
    ["mutable let", 'let script = `require("node:vm")`;', "!unresolved-executable"],
    [
      "reassigned const",
      'const script = `require("node:vm")`; script = "changed";',
      "!unresolved-executable",
    ],
    [
      "interpolated template",
      `const dependency = "node:vm"; const script = \`require("${interpolation}")\`;`,
      "!unresolved-executable",
    ],
    ["unknown identifier", "const script = makeScript();", "!unresolved-executable"],
    [
      "shadowed identifier",
      'const script = `require("node:vm")`; function run(script: string) { spawnSync("node", ["-e", script]); }',
      "!unresolved-executable",
    ],
    [
      "duplicate declarator",
      "const script = 'require(\"node:vm\")', script = 'require(\"node:fs\")';",
      "!unresolved-executable",
    ],
    [
      "dynamic child require",
      "const script = `require(dependencyName)`;",
      "!child-import:!unresolved-import",
    ],
  ])("keeps non-static child source unresolved: %s", (_label, declaration, expected) => {
    const references = sourceCode(
      `import { spawnSync } from "node:child_process"; ${declaration} spawnSync("node", ["-e", script]);`,
    );
    expect(references).toContain(expected);
  });

  test("resolves a static StringLiteral payload as child source", () => {
    const references = sourceCode(
      'import { spawnSync } from "node:child_process"; const script = \'require("node:fs")\'; spawnSync("node", ["-e", script]);',
    );
    expect(references).toContain("!child-import:node:fs");
    expect(references).not.toContain("!unresolved-executable");
  });
});
