import { describe, expect, test } from "bun:test";
import { adapterTest, read, references } from "./harness-suite-fixture-scratch";

describe("finite standard gate process and scratch import bindings", () => {
  test("rejects catalog drift and an extra dynamic import", () => {
    expect(
      references(adapterTest, read(adapterTest), (name) =>
        read(name).replace("/mermaid/runtime_definition.ts", "/mermaid/unowned.ts"),
      ),
    ).toContain("!unresolved-import");
    expect(
      references(adapterTest, `${read(adapterTest)}\nawait import(process.env.UNKNOWN_MODULE);`),
    ).toContain("!unresolved-import");
  });
});
