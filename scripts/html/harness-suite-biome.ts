import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import path from "node:path";
import { runInNewContext } from "node:vm";
import { parseSync, transformSync } from "@swc/core";
import { z } from "zod";
import { checkHarnessContract } from "./harness-contract";
import { executionGraph } from "./harness-contract-graph";
import { actualBiomeContext, biomeReferences } from "./harness-suite-fixture-biome";
import { observedUnitTool, typeScriptGraphFixture } from "./harness-suite-fixture-external-tools";

test("actual fixed Biome context has no dynamic executable and preserves executed argv object", () => {
  const source = actualBiomeContext();
  expect(biomeReferences(source)).not.toContain("!unresolved-executable");
  const module = parseSync(source, { syntax: "typescript" });
  const fn = module.body.find(
    (node) => node.type === "FunctionDeclaration" && node.identifier.value === "contextDiagnostics",
  );
  if (!fn) throw new Error("actual contextDiagnostics missing");
  const body = Buffer.from(source)
    .subarray(fn.span.start - module.span.start, fn.span.end - module.span.start)
    .toString();
  const emitted = transformSync(body, {
    jsc: { parser: { syntax: "typescript" }, target: "es2024" },
  }).code;
  const bytes = new Map<string, Buffer>();
  let executed: unknown;
  const invoke: unknown = runInNewContext(`${emitted}\ncontextDiagnostics`, {
    path,
    Buffer,
    createHash,
    fs: {
      writeFileSync: (file: string, value: Uint8Array) => bytes.set(file, Buffer.from(value)),
      lstatSync: () => ({ isFile: () => true, isSymbolicLink: () => false }),
      readFileSync: (file: string) => bytes.get(file) ?? Buffer.from("{}"),
    },
    Bun: {
      spawnSync: (argv: unknown) => {
        executed = argv;
        return { stdout: Buffer.from("stdout"), stderr: Buffer.from("stderr"), exitCode: 0 };
      },
    },
    inspectUnusedBiomeReport: () => [],
  });
  if (typeof invoke !== "function") throw new Error("actual function not returned");
  const result: unknown = invoke(
    "/unit",
    "/unit/data",
    "/unit/biome.json",
    "context",
    "const value = 1;",
  );
  const record = z.record(z.string(), z.unknown()).parse(result);
  expect(record.argv).toBe(executed);
  expect(z.array(z.string()).parse(executed)).toEqual([
    "bunx",
    "--no-install",
    "biome",
    "lint",
    "--config-path=/unit/biome.json",
    "--only=correctness/noUnusedVariables",
    "--only=correctness/noUnusedFunctionParameters",
    "--error-on-warnings",
    "--max-diagnostics=none",
    "--reporter=json",
    "--reporter-file=/unit/data/context.json",
    "/unit/data/context.js",
  ]);
  expect(bytes.get("/unit/data/context.stdout")?.toString()).toBe("stdout");
  expect(bytes.get("/unit/data/context.stderr")?.toString()).toBe("stderr");
});

test.each([
  ["different caller", "", ""],
  ["different function", "function contextDiagnostics(", "function otherDiagnostics("],
  ["mutable declaration", "const argv = [", "let argv = ["],
  ["unknown head", '"bunx",', "getBinary(),"],
  ["spread argv", '"bunx",', "...getArgs(),"],
  [
    "array mutation",
    "const child = Bun.spawnSync(argv",
    'argv.push("--require", "unknown"); const child = Bun.spawnSync(argv',
  ],
  [
    "reassignment",
    "const child = Bun.spawnSync(argv",
    "argv = replacement; const child = Bun.spawnSync(argv",
  ],
  [
    "shadowed launcher",
    "const child = Bun.spawnSync(argv",
    "const Bun = replacement; const child = Bun.spawnSync(argv",
  ],
  ["different logged argv", "    argv,", "    argv: [],"],
  [
    "overridden function",
    "function contextDiagnostics(",
    "function contextDiagnostics() { return {}; } function contextDiagnostics(",
  ],
])("fixed Biome context rejects %s", (name, before, after) => {
  const source = actualBiomeContext();
  if (before) expect(source).toContain(before);
  const changed = before ? source.replace(before, after) : source;
  expect(
    biomeReferences(changed, name === "different caller" ? "scripts/html/other.ts" : undefined),
  ).toContain("!unresolved-executable");
});

test.each([
  "undefined",
  "exception",
  "wrong caller",
  "wrong target",
  "empty pins",
  "official claim",
])("external tool rejects supplied record %s", (kind) => {
  const snapshot = typeScriptGraphFixture();
  snapshot.externalToolResolver = (request) => {
    if (kind === "undefined") return undefined;
    if (kind === "exception") throw new Error("binding unavailable");
    const binding = observedUnitTool(request);
    if (kind === "wrong caller") binding.caller = "scripts/html/other.ts";
    if (kind === "wrong target") binding.target = "node_modules/other/bin/tsc";
    if (kind === "empty pins") binding.inputPins = [];
    if (kind === "official claim") Reflect.set(binding, "artifactVerified", true);
    return binding;
  };
  snapshot.graph = executionGraph(
    snapshot.policy,
    snapshot.read,
    {},
    new Set(["zod", "@swc/core"]),
    [],
    undefined,
    snapshot.externalToolResolver,
  );
  expect(snapshot.graph.externalToolBindings).toEqual([]);
  expect(checkHarnessContract(snapshot).length).toBeGreaterThan(0);
});
