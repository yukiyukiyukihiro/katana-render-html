import { expect, test } from "bun:test";
import fs from "node:fs";
import path from "node:path";
import {
  moonRunContract,
  runtimeBundleCacheActionAuthorized,
  verifyMoonRun,
} from "./harness-contract-cli";
import { terminalRequest, withTerminalFixture } from "./harness-suite-fixture-terminal";
import { terminalValidationCases } from "./harness-suite-fixture-terminal-cases";
import { terminalAction } from "./harness-suite-fixture-terminal-model";

test.each(terminalValidationCases)("private Moon CLI validates %s", (_name, mutate, succeeds) => {
  withTerminalFixture((fixture) => {
    mutate(fixture);
    const request = terminalRequest(fixture);
    const child = Bun.spawnSync(
      ["bun", path.join(import.meta.dir, "harness-contract-cli.ts"), "--verify-moon-run"],
      { cwd: fixture.root, stdin: Buffer.from(JSON.stringify(request)), timeout: 4000 },
    );
    expect(child.exitCode).toBe(succeeds ? 0 : 1);
    if (succeeds) {
      const proof: unknown = JSON.parse(child.stdout.toString());
      expect(proof).toEqual({
        schema: 1,
        status: "verified",
        reportSha256: request.reportSha256,
        inputSha256: request.inputSha256Before,
        head: request.headBefore,
        startedNs: request.startedNs,
        finishedNs: request.finishedNs,
        reportMtimeNs: request.reportMtimeNs,
      });
    } else {
      expect(child.stdout.toString()).toBe("");
      expect(child.stderr.toString()).toMatch(/Error/);
    }
  });
});

test("runtime bundle cache leaf is authorized in the coverage closure but synthetic proof is rejected", () => {
  withTerminalFixture((fixture) => {
    expect(runtimeBundleCacheActionAuthorized(fixture.contract, "krr:runtime-bundle-check")).toBe(
      true,
    );
    const action = terminalAction(fixture, "krr:runtime-bundle-check");
    action.status = "cached";
    action.operations = [
      { status: "passed", meta: { type: "hash-generation", hash: "1".repeat(64) } },
      { status: "cached", meta: { type: "task-execution" } },
    ];
    const request = terminalRequest(fixture);
    expect(() => verifyMoonRun(fixture.root, request)).toThrow(
      "cached Moon report is not the current on-disk run report",
    );
  });
});

test.each([
  ["workspace version", ".moon/workspace.yml", "=2.6.8", "=2.6.4"],
  ["manifest version", "package.json", '"@moonrepo/cli": "2.6.8"', '"@moonrepo/cli": "2.6.4"'],
  ["lock workspace version", "bun.lock", '"@moonrepo/cli": "2.6.8"', '"@moonrepo/cli": "2.6.4"'],
  ["lock executable version", "bun.lock", "@moonrepo/cli@2.6.8", "@moonrepo/cli@2.6.4"],
  [
    "lock platform version",
    "bun.lock",
    "@moonrepo/core-macos-arm64@2.6.8",
    "@moonrepo/core-macos-arm64@2.6.4",
  ],
] as const)("Moon run contract rejects mismatched %s", (_label, name, original, replacement) => {
  withTerminalFixture((fixture) => {
    const file = path.join(fixture.root, name);
    const source = fs.readFileSync(file, "utf8");
    const changed = source.replace(original, replacement);
    expect(changed).not.toBe(source);
    fs.writeFileSync(file, changed);
    expect(() => moonRunContract(fixture.root)).toThrow();
  });
});

test.each([
  [
    "additional exclusion",
    (source: string) =>
      source.replace('    - "!/.moon/cache/**"', '    - "!/.moon/cache/**"\n    - "!/target/**"'),
  ],
  ["broader cache exclusion", (source: string) => source.replace("!/.moon/cache/**", "!/.moon/**")],
  [
    "additional hasher setting",
    (source: string) =>
      source.replace(
        "hasher:\n  ignorePatterns:",
        "hasher:\n  cacheDirectory: .moon/cache\n  ignorePatterns:",
      ),
  ],
] as const)("Moon run contract rejects %s", (_mutation, mutate) => {
  withTerminalFixture((fixture) => {
    const workspacePath = path.join(fixture.root, ".moon/workspace.yml");
    const source = fs.readFileSync(workspacePath, "utf8");
    const changed = mutate(source);
    expect(changed).not.toBe(source);
    fs.writeFileSync(workspacePath, changed);
    expect(() => moonRunContract(fixture.root)).toThrow();
  });
});
