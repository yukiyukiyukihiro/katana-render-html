import { describe, expect, test } from "bun:test";
import { sourceCode } from "./harness-contract-graph";
import { fixture, replaceSources } from "./harness-suite-fixture-snapshot";

describe("static Node eval child dependencies", () => {
  test.each([
    ["spread payload", 'spawnSync("node", ["-e", ...script]);', false],
    ["spread flag", 'spawnSync("node", [...["-e"], script]);', false],
    [
      "spread preload tail",
      'spawnSync("node", ["-e", script, ...["--require", "node:fs"]]);',
      false,
    ],
    ["unknown preload tail", 'spawnSync("node", ["-e", script, "--require", getModule()]);', false],
    ["known preload tail", 'spawnSync("node", ["-e", script, "--require", "node:fs"]);', false],
    ["outer argv spread", 'spawnSync("node", ...["-e", script]);', false],
    ["outer options spread", 'spawnSync("node", ["-e", script], ...options);', false],
    ["Bun tool spread", 'Bun.spawnSync([..."node", "-e", script]);', false],
    [
      "direct TDZ",
      'spawnSync("node", ["-e", script]); const script = `require("node:vm")`;',
      false,
    ],
    [
      "closure TDZ",
      'run(); const script = `require("node:vm")`; function run() { spawnSync("node", ["-e", script]); }',
      false,
    ],
    ["outer closure", 'function run() { spawnSync("node", ["-e", script]); } run();', false],
    ["arrow capture", '(() => spawnSync("node", ["-e", script]))();', false],
    [
      "default parameter capture",
      'run(); function run(value = spawnSync("node", ["-e", script])) {}',
      false,
    ],
    ["outer nested block", '{ spawnSync("node", ["-e", script]); }', false],
    [
      "cross switch cases",
      'switch (value) { case 0: const localScript = `require("node:vm")`; break; case 1: spawnSync("node", ["-e", localScript]); }',
      false,
    ],
    [
      "same callback block",
      'test("probe", () => { const localScript = `require("node:vm")`; spawnSync("node", ["-e", localScript]); });',
      true,
    ],
    [
      "same function block",
      'run(); function run() { const localScript = `require("node:vm")`; spawnSync("node", ["-e", localScript]); }',
      true,
    ],
    [
      "same nested block",
      'if (value) { const localScript = `require("node:vm")`; spawnSync("node", ["-e", localScript]); }',
      true,
    ],
    [
      "same switch case",
      'switch (value) { case 0: const localScript = `require("node:vm")`; spawnSync("node", ["-e", localScript]); break; }',
      true,
    ],
    [
      "ordered declarators",
      'const localScript = `require("node:vm")`, result = spawnSync("node", ["-e", localScript]);',
      true,
    ],
  ])(
    "requires exact eval argv and an initialized same execution block: %s",
    (label, code, accepted) => {
      const declaration =
        label === "direct TDZ" || label === "closure TDZ"
          ? ""
          : 'const script = `require("node:vm")`;';
      const source = `import "./helper"; import { spawnSync } from "node:child_process"; ${declaration} ${code}`;
      const references = sourceCode(source);
      const snapshot = fixture();
      replaceSources(snapshot, { "scripts/html/main.ts": source });
      if (accepted) {
        expect(references).toContain("!child-import:node:vm");
        expect(references).not.toContain("!unresolved-executable");
        expect(snapshot.graph.errors).toEqual([]);
      } else {
        expect(references).toContain("!unresolved-executable");
        expect(snapshot.graph.errors).toContain("unresolved/external code: !unresolved-executable");
      }
    },
  );
});
