import { describe, expect, test } from "bun:test";
import { adapterTest, gate, read, references } from "./harness-suite-fixture-scratch";

describe("finite standard gate process and scratch import bindings", () => {
  test.each([
    ["additional caller invocation", "", "\nrunDuplicationCli('/untrusted', ['--help']);\n"],
    ["global runtime alias", "", "\nconst childRuntime = Bun;\n"],
    ["copy source", '"owned-source-inventory.ts"', '"unreviewed-source.ts"'],
    ["copy destination", '"scripts/quality"', '"scripts/unreviewed"'],
    ["import alias", "  copyFileSync,", "  copyFileSync as copySource,"],
    [
      "source hash assertion",
      "sha256(readFileSync(path.join(import.meta.dir, source))),",
      "sha256(readFileSync(path.join(import.meta.dir, source))).toUpperCase(),",
    ],
    [
      "spawn substitution",
      "Bun.spawnSync([process.execPath, script, ...args], { cwd: repo });",
      'Bun.spawnSync(["bun", script, ...args], { cwd: repo });',
    ],
    [
      "additional command",
      "return Bun.spawnSync([process.execPath, script, ...args], { cwd: repo });",
      'Bun.spawnSync(["bun", "scripts/child.ts"]); return Bun.spawnSync([process.execPath, script, ...args], { cwd: repo });',
    ],
    [
      "shadowed runtime",
      "function runDuplicationCli(repo: string, args: string[]):",
      "function runDuplicationCli(repo: string, args: string[], Bun: unknown):",
    ],
  ])("rejects duplication CLI origin after %s mutation", (_label, before, after) => {
    const testPath = "scripts/quality/duplication-check_test.ts";
    const source = read(testPath);
    if (before) expect(source).toContain(before);
    const changed = before ? source.replace(before, after) : source + after;
    const importedAlias =
      _label === "import alias" ? changed.replaceAll("copyFileSync(", "copySource(") : changed;
    expect(importedAlias).not.toBe(source);
    expect(references(testPath, importedAlias)).toContain("!unresolved-executable");
  });

  test.each([
    ["raw diagnostic cap", "--max-diagnostics=none", "--max-diagnostics=1"],
    [
      "argv mutation",
      "const started = performance.now(),",
      'argv.push("--skip-errors"); const started = performance.now(),',
    ],
    [
      "Node query",
      "platform:process.platform,arch:process.arch",
      "platform:process.platform,arch:process.arch,extra:process.env",
    ],
    ["Node helper flag", '"--experimental-strip-types"', '"--eval"'],
  ])("rejects %s rather than accepting an unknown process", (_label, before, after) => {
    const source = read(gate).replace(before, after);
    expect(source).not.toBe(read(gate));
    expect(references(gate, source)).toContain("!unresolved-executable");
  });

  test("binds only the existing native receipt Git inventory tuples", () => {
    const name = "scripts/mermaid/native-build-receipt.ts",
      source = read(name);
    expect(references(name)).not.toContain("!unresolved-executable");
    expect(references(name, `\n\n${source}`)).not.toContain("!unresolved-executable");
    for (const [before, after] of [
      ['executable = "git"', 'executable = "node"'],
      ['["ls-files", "-z"]', '["ls-files", "--recurse-submodules", "-z"]'],
      ['["ls-files", "--others", "--exclude-standard", "-z"]', '["ls-files", "--others", "-z"]'],
      ["[...currentPaths]", "[currentPaths]"],
    ] as const) {
      expect(source.replace(before, after)).not.toBe(source);
      expect(references(name, source.replace(before, after))).toContain("!unresolved-executable");
    }
  });

  test("Git inventory rejects native/default and managed/pinned executable consumer drift", () => {
    const name = "scripts/mermaid/native-build-receipt.ts",
      source = read(name);
    expect(
      references(
        name,
        source.replace(
          "assertCurrentGitSourceSet(workingDirectory, manifest.files)",
          "assertCurrentGitSourceSet(workingDirectory, manifest.files, process.execPath)",
        ),
      ),
    ).toContain("!unresolved-executable");
    expect(
      references(name, source, (path) =>
        path === "scripts/mermaid/native-cli-managed-inputs.ts"
          ? read(path).replace(
              "snapshot.tools.git.path, snapshot.environment",
              "process.execPath, snapshot.environment",
            )
          : read(path),
      ),
    ).toContain("!unresolved-executable");
  });

  test("rejects a weakened package Biome command", () => {
    expect(
      references(gate, read(gate), (name) =>
        name === "package.json"
          ? read(name).replace("biome check --error-on-warnings", "biome check")
          : read(name),
      ),
    ).toContain("!unresolved-executable");
  });

  test.each([
    [
      "factory path",
      "await import(path.join(selectedRoot, entrypointOwnerPaths[1]))",
      "await import(path.join(selectedRoot, entrypointOwnerPaths[0]))",
    ],
    [
      "producer copy",
      "fs.copyFileSync(path.join(root, dom), path.join(selectedRoot, dom))",
      "fs.copyFileSync(path.join(root, dom), path.join(selectedRoot, dom + '.js'))",
    ],
    ["fake SDK output", '()=>()=>"FAKE"', '() => () => import("node:child_process")'],
  ])("rejects changed %s scratch consumer ownership", (_label, before, after) => {
    const source = read(adapterTest).replace(before, after);
    expect(source).not.toBe(read(adapterTest));
    expect(references(adapterTest, source)).toContain("!unresolved-import");
  });
});
