import { expect, test } from "bun:test";
import fs from "node:fs";
import path from "node:path";
import { parseSync } from "@swc/core";
import { z } from "zod";
import { sourceCode } from "./harness-contract-graph";

test("actual TypeScript calls use the pinned compiler without a wrapper", () => {
  const caller = path.join(import.meta.dir, "../runtime-bundles/runtime-bundle-checks_test.ts");
  const source = fs.readFileSync(caller, "utf8");
  const module = parseSync(source, { syntax: "typescript" });
  const calls: Array<{ span: { start: number; end: number } }> = [];
  const visit = (value: unknown): void => {
    if (Array.isArray(value)) {
      for (const child of value) visit(child);
      return;
    }
    const node = z.record(z.string(), z.unknown()).safeParse(value);
    if (!node.success) return;
    const call = z
      .object({
        type: z.literal("CallExpression"),
        callee: z.object({ type: z.literal("Identifier"), value: z.literal("spawnSync") }),
        arguments: z.array(z.object({ expression: z.unknown() })),
        span: z.object({ start: z.number(), end: z.number() }),
      })
      .safeParse(node.data);
    if (call.success) calls.push(call.data);
    for (const child of Object.values(node.data)) visit(child);
  };
  visit(module);
  expect(calls.length).toBe(2);
  for (const call of calls) {
    const actualCall = Buffer.from(source)
      .subarray(call.span.start - module.span.start, call.span.end - module.span.start)
      .toString();
    expect(actualCall).toMatch(/^spawnSync\(\s*"bunx",\s*\["--no-install",\s*"tsc",/);
    const references = sourceCode(`import { spawnSync } from "node:child_process"; ${actualCall};`);
    expect(references).not.toContain("!unresolved-executable");
  }
  expect(sourceCode(source)).not.toContain("!unresolved-executable");
});
