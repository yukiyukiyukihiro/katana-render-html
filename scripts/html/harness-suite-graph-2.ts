import { expect, test } from "bun:test";
import { checkHarnessContract } from "./harness-contract";
import { observedUnitTool, typeScriptGraphFixture } from "./harness-suite-fixture-external-tools";

test("keeps an unverified TypeScript executable external while rejecting the failed binding", () => {
  const snapshot = typeScriptGraphFixture();
  snapshot.externalToolResolver = (request) => {
    const binding = observedUnitTool(request);
    Reflect.set(binding.runtime, "version", "1.4.4");
    return binding;
  };
  expect(snapshot.graph.local.has("node_modules/typescript/bin/tsc")).toBe(false);
  expect(snapshot.graph.ci.has("node_modules/typescript/bin/tsc")).toBe(false);
  expect(checkHarnessContract(snapshot)).toEqual(
    expect.arrayContaining([
      "external tool binding changed/unverified: node_modules/typescript/bin/tsc",
    ]),
  );
});
