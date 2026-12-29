import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { declaredValidationCode } from "./harness-contract";
import { justRecipes, shellWords, sourceCode } from "./harness-contract-graph";
import { terminalSourceMutations } from "./harness-suite-fixture-terminal-mutations";
import authority from "./moon-authority-inputs.json";

const root = path.resolve(import.meta.dir, "../..");
const read = (file: string) =>
  fs.readFileSync(path.join(root, file), "utf8").replaceAll("\r\n", "\n");

test("collects validation programs from nested declarations and rejects invalid paths", () => {
  const programs = [{ codePaths: ["scripts/html/a.ts"] }, { child: { runnerPath: "b.py" } }];
  expect(declaredValidationCode(programs)).toEqual(["scripts/html/a.ts", "b.py"]);
  expect(() => declaredValidationCode({ executableCodePaths: ["notes.md"] })).toThrow();
});

test("follows module references and Just commands across the graph modules", () => {
  expect(sourceCode('import "./base"; export { name } from "./values";')).toEqual([
    "./base",
    "./values",
  ]);
  const command = justRecipes("verify:\n    bun run check\n").get("verify");
  if (!command) throw new Error("missing recipe");
  expect(shellWords(command.trim())).toEqual(["bun", "run", "check"]);
});

test("tracks every executable harness module and pins CLI source contents", () => {
  const modules = fs
    .readdirSync(import.meta.dir)
    .filter(
      (file) =>
        /^harness-(?:graph-|scope-|cli-).+\.ts$/.test(file) ||
        /^harness-contract(?:-graph|-cli)?\.ts$/.test(file),
    )
    .map((file) => `scripts/html/${file}`);
  const inputs = new Set(Object.keys(authority.inputs));
  const registry = read("scripts/html/harness-graph-ci-leaves.ts");
  const pins = new Map(
    [
      ...registry.matchAll(
        /"(scripts\/html\/harness-(?:cli-[\w-]+|contract-cli)\.ts)":\s*"([0-9a-f]{64})"/g,
      ),
    ].map((m) => [m[1], m[2]]),
  );
  const cli = modules.filter(
    (file) => file.includes("/harness-cli-") || file.endsWith("/harness-contract-cli.ts"),
  );
  expect([...pins.keys()].sort()).toEqual(cli.sort());
  for (const file of modules) expect(inputs.has(file), file).toBe(true);
  for (const file of cli)
    expect(pins.get(file), file).toBe(createHash("sha256").update(read(file)).digest("hex"));
});

test.each(terminalSourceMutations.filter(([, file]) => file !== "bridge"))(
  "the CLI fixture edits the source that owns %s",
  (_name, file, mutate) => {
    const original = read(file);
    expect(mutate(original)).not.toBe(original);
  },
);
