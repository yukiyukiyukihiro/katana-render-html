import { expect, test } from "bun:test";
import fs from "node:fs";
import path from "node:path";
import { sourceCode } from "./harness-contract-graph";

test.each([
  ["unknown command", 'Bun.spawnSync([tool, "-p", archive, member]);'],
  ["unzip operation", 'Bun.spawnSync(["unzip", "-x", archive, member]);'],
  ["unzip prefix spread", 'Bun.spawnSync(["unzip", ...prefix, archive, member]);'],
  ["unzip extra", 'Bun.spawnSync(["unzip", "-p", archive, member, extra]);'],
  ["zip spread", 'Bun.spawnSync(["zip", "-q", ...data]);'],
  ["GitHub unknown host", 'Bun.spawnSync(["gh", "auth", "token", "--hostname", host]);'],
  ["GitHub extra", 'Bun.spawnSync(["gh", "auth", "token", "--hostname", "github.com", extra]);'],
  ["Git prefix spread", 'Bun.spawnSync(["git", ...prefix, "-z"]);'],
  ["Git unknown subcommand", 'Bun.spawnSync(["git", command, ...flags, "-z"]);'],
  ["Git noninventory spread", 'Bun.spawnSync(["git", "status", ...flags, "-z"]);'],
  ["Git missing suffix", 'Bun.spawnSync(["git", "ls-files", ...flags]);'],
])("finite external data command rejects %s", (_name, source) => {
  expect(sourceCode(source)).toContain("!unresolved-executable");
});

test.each([
  ["Bun.spawnSync([process.execPath, script, ...args]);", "!execute-local:duplication-check.ts"],
  ['Bun.spawnSync(["bun", script, ...args]);', "!execute-local:duplication-check.ts"],
  [
    'Bun.spawnSync(["bun", "scripts/runtime-assets/update.ts", ...args]);',
    "!execute:scripts/runtime-assets/update.ts",
  ],
  [
    'Bun.spawn(["bun", "run", "scripts/runtime-assets/update.ts", ...args.slice(2)]);',
    "!execute:scripts/runtime-assets/update.ts",
  ],
])("selected managed source retains its edge before data spread: %s", (call, expected) => {
  const source = `import path from "node:path"; function run(args: string[]) { const script = path.join(import.meta.dir, "duplication-check.ts"); ${call} }`;
  const references = sourceCode(source);
  expect(references).toContain(expected);
  expect(references).not.toContain("!unresolved-executable");
});

test.each([
  [
    "path TDZ",
    'Bun.spawnSync([process.execPath, script, ...args]); const script = path.join(import.meta.dir, "child.ts");',
  ],
  [
    "cross closure",
    'const script = path.join(import.meta.dir, "child.ts"); function run() { Bun.spawnSync([process.execPath, script, ...args]); }',
  ],
  [
    "mutable path",
    'let script = path.join(import.meta.dir, "child.ts"); Bun.spawnSync([process.execPath, script, ...args]);',
  ],
  [
    "reassigned path",
    'const script = path.join(import.meta.dir, "child.ts"); script = getPath(); Bun.spawnSync([process.execPath, script, ...args]);',
  ],
  [
    "reassigned provider",
    'path = getPath(); const script = path.join(import.meta.dir, "child.ts"); Bun.spawnSync([process.execPath, script, ...args]);',
  ],
  [
    "shadowed path",
    'function run(path: unknown) { const script = path.join(import.meta.dir, "child.ts"); Bun.spawnSync([process.execPath, script, ...args]); }',
  ],
  [
    "shadowed runtime",
    'function run(process: unknown) { const script = path.join(import.meta.dir, "child.ts"); Bun.spawnSync([process.execPath, script, ...args]); }',
  ],
  [
    "computed runtime",
    'const script = path.join(import.meta.dir, "child.ts"); Bun.spawnSync([process["execPath"], script, ...args]);',
  ],
  ["unknown child", 'Bun.spawnSync(["bun", child, ...args]);'],
  ["prefix spread", 'Bun.spawnSync(["bun", ...prefix, "scripts/child.ts", ...args]);'],
  ["package route spread", 'Bun.spawnSync(["bun", "run", "package-task", ...args]);'],
  ["eval tail", 'Bun.spawnSync(["node", "-e", "void 0", ...args]);'],
])("managed source selection rejects %s", (_name, body) => {
  expect(sourceCode(`import path from "node:path"; ${body}`)).toContain("!unresolved-executable");
});

test.each([
  ["scripts/quality/owned-source-inventory.ts", undefined],
  ["scripts/runtime-assets/depends-update-all.ts", "!execute:scripts/runtime-assets/update.ts"],
  ["scripts/runtime-assets/drawio-war-extractor.ts", undefined],
  ["scripts/runtime-assets/latest-check.ts", undefined],
  ["scripts/runtime-assets/update_test.ts", undefined],
])("actual bounded data or managed-source caller remains classified: %s", (name, child) => {
  const source = fs.readFileSync(path.join(import.meta.dir, "../..", name), "utf8");
  const references = sourceCode(source, { name, read: () => undefined });
  expect(references).not.toContain("!unresolved-executable");
  if (child) expect(references).toContain(child);
});
