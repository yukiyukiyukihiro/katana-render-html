import { expect, test } from "bun:test";
import fs from "node:fs";
import path from "node:path";
import { checkHarnessContract } from "./harness-contract";
import { executionGraph } from "./harness-contract-graph";
import { observedUnitTool, typeScriptGraphFixture } from "./harness-suite-fixture-external-tools";

test("executionGraph keeps pure source analysis and resolver observations in both lanes", () => {
  const snapshot = typeScriptGraphFixture();
  const caller = "scripts/quality/owned-type-projects.ts";
  const prior = snapshot.read;
  let callerReads = 0;
  let resolverCalls = 0;
  const graph = executionGraph(
    snapshot.policy,
    (name) => {
      if (name === caller) callerReads += 1;
      return prior(name);
    },
    {},
    new Set(["zod", "@swc/core"]),
    [],
    undefined,
    (request) => {
      resolverCalls += 1;
      return observedUnitTool(request);
    },
  );
  expect(callerReads).toBe(2);
  expect(resolverCalls).toBe(2);
  expect(graph.externalToolBindings?.map(({ lane, target }) => [lane, target])).toEqual([
    ["local", "node_modules/typescript/bin/tsc"],
    ["ci", "node_modules/typescript/bin/tsc"],
  ]);
});

test("executionGraph does not reuse a parsed source after a changed invocation", () => {
  const caller = "scripts/quality/owned-type-projects.ts";
  const actual = fs.readFileSync(
    path.join(import.meta.dir, "../quality/owned-type-projects.ts"),
    "utf8",
  );
  const original = typeScriptGraphFixture(actual);
  const changedSource = actual.replace(
    "const authorities = typeAuthorities(root, name);",
    'execFileSync(process.execPath, ["unknown.ts"]); const authorities = typeAuthorities(root, name);',
  );
  expect(changedSource).not.toBe(actual);
  const changed = typeScriptGraphFixture(changedSource);
  expect(original.graph.externalToolBindings).not.toEqual([]);
  expect(changed.graph.externalToolBindings).toEqual([]);
  expect(checkHarnessContract(changed).length).toBeGreaterThan(0);
  expect(changed.graph.errors).not.toContain(`missing code: ${caller}`);
});

test("executionGraph walkers do not mutate the AST reused across lanes", () => {
  const bindings = typeScriptGraphFixture().graph.externalToolBindings ?? [];
  expect(bindings.map(({ lane }) => lane)).toEqual(["local", "ci"]);
  const withoutLane = bindings.map(({ lane: _lane, ...binding }) => binding);
  expect(withoutLane[0]).toEqual(withoutLane[1]);
  expect(withoutLane[0]).not.toBe(withoutLane[1]);
});

test.each([
  ["other bootstrap", "../../node_modules/typescript/bin/tsc", "../../node_modules/other/bin/tsc"],
  ["different method", "execFileSync(", "spawnSync("],
  ["unsafe configuration", "const config = safeFile(root, name);", "const config = name;"],
  ["preload tail", '"--showConfig",', '"--require", "unknown-preload", "--showConfig",'],
  ["spread array", '"--showConfig",', '...flags, "--showConfig",'],
  ["weak path check", "fs.lstatSync(current).isSymbolicLink()", "false"],
  [
    "overridden path check",
    "export function safeFile(",
    "export function safeFile(root: string, name: string) { return name; } export function safeFile(",
  ],
  [
    "new launch",
    "const authorities = typeAuthorities(root, name);",
    'execFileSync(process.execPath, ["unknown.ts"]); const authorities = typeAuthorities(root, name);',
  ],
  [
    "compiler runtime pin drift",
    'process.versions.bun !== "1.4.5"',
    'process.versions.bun !== "1.4.6"',
  ],
])("external tool rejects changed actual route %s", (_name, before, after) => {
  const actual = fs.readFileSync(
    path.join(import.meta.dir, "../quality/owned-type-projects.ts"),
    "utf8",
  );
  expect(actual).toContain(before);
  const snapshot = typeScriptGraphFixture(actual.replace(before, after));
  expect(snapshot.graph.externalToolBindings).toEqual([]);
  expect(checkHarnessContract(snapshot).length).toBeGreaterThan(0);
});

test.each([
  "missing resolver",
  "undefined record",
  "changed pins",
  "changed runtime version",
  "changed caller",
  "untracked caller",
])("external tool rejects post-graph %s", (kind) => {
  const snapshot = typeScriptGraphFixture();
  if (kind === "missing resolver") delete snapshot.externalToolResolver;
  else if (kind === "undefined record") snapshot.externalToolResolver = () => undefined;
  else if (kind === "changed pins")
    snapshot.externalToolResolver = (request) => ({
      ...observedUnitTool(request),
      runtime: { kind: "bun", version: "1.4.5", path: "/different/bun", sha256: "2".repeat(64) },
    });
  else if (kind === "changed runtime version")
    snapshot.externalToolResolver = (request) => {
      const binding = observedUnitTool(request);
      Reflect.set(binding.runtime, "version", "1.4.4");
      return binding;
    };
  else if (kind === "changed caller") {
    const prior = snapshot.read;
    snapshot.read = (name) =>
      name === "scripts/quality/owned-type-projects.ts"
        ? `${prior(name)}\n// changed bytes\n`
        : prior(name);
  } else snapshot.tracked.delete("scripts/quality/owned-type-projects.ts");
  expect(checkHarnessContract(snapshot).length).toBeGreaterThan(0);
});
