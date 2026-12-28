import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { verifyMoonRun } from "./harness-contract-cli";
import { sourceCode } from "./harness-contract-graph";
import { terminalRequest, withTerminalFixture } from "./harness-suite-fixture-terminal";

test("private Moon CLI defaults omitted request entry to coverage", () => {
  withTerminalFixture((fixture) => {
    const workspacePath = path.join(fixture.root, ".moon/workspace.yml");
    const workspaceSha = createHash("sha256").update(fs.readFileSync(workspacePath)).digest("hex");
    expect(fixture.contract.inputSha256[".moon/workspace.yml"]).toBe(workspaceSha);
    delete fixture.request.entry;
    expect(verifyMoonRun(fixture.root, terminalRequest(fixture)).status).toBe("verified");
  });
});

test("private Moon CLI rejects unknown arguments and a repository subdirectory", () => {
  withTerminalFixture((fixture) => {
    const request = terminalRequest(fixture);
    expect(() => verifyMoonRun(fixture.root, request)).not.toThrow();
    const unknown = Bun.spawnSync(
      [
        "bun",
        path.join(import.meta.dir, "harness-contract-cli.ts"),
        "--verify-moon-run",
        "--report-path",
        "private.html",
      ],
      { cwd: fixture.root, stdin: Buffer.from(JSON.stringify(request)), timeout: 4000 },
    );
    expect(unknown.exitCode).toBe(1);
    expect(unknown.stdout.toString()).toBe("");
    const subdirectory = Bun.spawnSync(
      ["bun", path.join(import.meta.dir, "harness-contract-cli.ts"), "--verify-moon-run"],
      {
        cwd: path.join(fixture.root, "scripts"),
        stdin: Buffer.from(JSON.stringify(request)),
        timeout: 4000,
      },
    );
    expect(subdirectory.exitCode).toBe(1);
    expect(subdirectory.stdout.toString()).toBe("");
    expect(subdirectory.stderr.toString()).toContain("physical Git repository root");
  });
});

test.each([
  ["unknown command string", 'Bun.spawnSync("unknown-tool --version");', false],
  [
    "unknown exec command",
    'import { execSync } from "node:child_process"; execSync("unknown-tool --version");',
    false,
  ],
  ["unknown head", 'Bun.spawnSync([getBinary(), "--version"]);', false],
  ["unknown tool", 'Bun.spawnSync(["unknown-tool", "--version"]);', false],
  ["external spread", 'Bun.spawnSync(["bunx", ...getArgs()]);', false],
  ["external tool missing", 'Bun.spawnSync(["bunx", "--no-install", getTool()]);', false],
  ["different package", 'Bun.spawnSync(["bunx", "--no-install", "other-tool"]);', false],
  ["assignment compound", 'let argv; Bun.spawnSync(argv += ["git", "status"]);', false],
  ["assignment member", 'const state = {}; Bun.spawnSync(state.argv = ["git", "status"]);', false],
  [
    "assignment nested unknown",
    'let argv, other; Bun.spawnSync(argv = other = ["git", "status"]);',
    false,
  ],
  ["assignment spread", 'let argv; Bun.spawnSync(argv = ["bunx", ...args]);', false],
  ["fixed Git", 'Bun.spawnSync(["git", "ls-files", "--cached", "-z"]);', true],
  ["fixed image tool data", 'Bun.spawnSync(["magick", "compare", input, output]);', true],
  ["fixed Biome", 'Bun.spawnSync(["bunx", "--no-install", "biome", "lint", file]);', true],
  [
    "fixed TypeScript",
    'Bun.spawnSync(["bunx", "--no-install", "tsc", "--showConfig", config]);',
    true,
  ],
  ["fixed Just version probe", 'Bun.spawnSync(["just", "--version"]);', true],
  ["fixed Bash version probe", 'Bun.spawnSync(["bash", "--version"]);', true],
  ["fixed Node version probe", 'Bun.spawnSync(["node", "--version"]);', true],
  [
    "fixed Moon wrapper version probe",
    'Bun.spawnSync(["node", "node_modules/@moonrepo/cli/moon.js", "--version"]);',
    true,
  ],
  [
    "fixed Playwright Test runner",
    'Bun.spawnSync(["node", "node_modules/playwright/cli.js", "test", "--config", "scripts/html/playwright.config.ts"]);',
    true,
  ],
  ["Just version extra argument", 'Bun.spawnSync(["just", "--version", "--verbose"]);', false],
  ["Bash version wrong flag", 'Bun.spawnSync(["bash", "-version"]);', false],
  ["Node version extra argument", 'Bun.spawnSync(["node", "--version", "--json"]);', false],
  [
    "Moon wrapper path drift",
    'Bun.spawnSync(["node", "node_modules/other/moon.js", "--version"]);',
    false,
  ],
  [
    "Moon wrapper extra argument",
    'Bun.spawnSync(["node", "node_modules/@moonrepo/cli/moon.js", "--version", "--json"]);',
    false,
  ],
  [
    "Moon wrapper spread argument",
    'Bun.spawnSync(["node", "node_modules/@moonrepo/cli/moon.js", ...args]);',
    false,
  ],
  [
    "Playwright runner extra argument",
    'Bun.spawnSync(["node", "node_modules/playwright/cli.js", "test", "--config", "scripts/html/playwright.config.ts", "--grep", "catalog"]);',
    false,
  ],
  [
    "Playwright runner config drift",
    'Bun.spawnSync(["node", "node_modules/playwright/cli.js", "test", "--config", "scripts/html/other.config.ts"]);',
    false,
  ],
  ["dynamic metadata executable", 'Bun.spawnSync([executable, "--version"]);', false],
  [
    "unsupported argv assignment",
    'let argv; Bun.spawnSync(argv = ["bunx", "--no-install", "biome", "lint", file]);',
    false,
  ],
])("external command boundary %s", (_name, source, accepted) => {
  expect(sourceCode(source).includes("!unresolved-executable")).toBe(!accepted);
});
