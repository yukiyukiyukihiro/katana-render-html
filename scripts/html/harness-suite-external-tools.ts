import { expect, spyOn, test } from "bun:test";
import path from "node:path";
import { changedCompilerInputRead } from "../quality/compiler-input-test-helper";
import { checkHarnessContract } from "./harness-contract";
import { repositorySnapshot } from "./harness-contract-cli";
import { typeScriptGraphFixture } from "./harness-suite-fixture-external-tools";

test("external tool binding is separate from owned sources and retains both lane edges", () => {
  const snapshot = typeScriptGraphFixture();
  expect(checkHarnessContract(snapshot)).toEqual([]);
  expect(snapshot.graph.externalToolBindings?.map(({ lane, target }) => [lane, target])).toEqual([
    ["local", "node_modules/typescript/bin/tsc"],
    ["ci", "node_modules/typescript/bin/tsc"],
  ]);
  expect(snapshot.graph.local.has("node_modules/typescript/bin/tsc")).toBe(false);
  expect(snapshot.graph.ci.has("node_modules/typescript/bin/tsc")).toBe(false);
});

test("actual repository keeps the public compiler resolver fresh after graph inspection", () => {
  const root = path.resolve(import.meta.dir, "../..");
  const snapshot = repositorySnapshot(root, []);
  const request = snapshot.graph.externalToolBindings?.[0];
  if (!request) throw new Error("actual TypeScript bootstrap request missing");
  const resolve = snapshot.externalToolResolver;
  if (!resolve) throw new Error("actual TypeScript compiler resolver missing");
  expect(resolve(request)).toBeDefined();
  const read = changedCompilerInputRead(root, spyOn);
  try {
    expect(() => resolve(request)).toThrow(
      "TypeScript compiler input changed: node_modules/typescript/lib/tsc.js",
    );
  } finally {
    read.mockRestore();
  }
});

test("external tool reports a post-graph resolver failure as unavailable", () => {
  const snapshot = typeScriptGraphFixture();
  snapshot.externalToolResolver = () => {
    throw new Error("TypeScript compiler input changed: node_modules/typescript/lib/tsc.js");
  };
  expect(checkHarnessContract(snapshot)).toContain(
    "external tool binding unavailable: node_modules/typescript/bin/tsc",
  );
});
