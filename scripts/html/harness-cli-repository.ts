import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import type { z } from "zod";
import { moonTimestamp } from "./harness-cli-report-shape";
import {
  head,
  type inputSha256,
  type MoonAuthorityName,
  moonAuthorityNames,
  moonAuthorityRegistry,
} from "./harness-cli-schema";
import moonAuthorityInputs from "./moon-authority-inputs.json";

function bytesSha256(bytes: Uint8Array): string {
  return createHash("sha256").update(bytes).digest("hex");
}
function authorityBytes(root: string, name: (typeof moonAuthorityNames)[number]): Buffer {
  const file = path.resolve(root, name);
  if (
    !file.startsWith(`${root}${path.sep}`) ||
    !fs.realpathSync(file).startsWith(`${root}${path.sep}`)
  )
    throw new Error(`external Moon authority: ${name}`);
  if (!fs.lstatSync(file).isFile()) throw new Error(`non-regular Moon authority: ${name}`);
  return fs.readFileSync(file);
}
function validatedMoonAuthorityNames(): readonly MoonAuthorityName[] {
  const registry = moonAuthorityRegistry.parse(moonAuthorityInputs);
  const names = Object.keys(registry.inputs);
  if (
    !names.includes("scripts/html/moon-authority-inputs.json") ||
    !names.includes("scripts/html/harness-contract-cli.ts") ||
    !names.includes("scripts/hooks/run_parallel_checks.py") ||
    names.some(
      (name) =>
        name.startsWith("/") ||
        name.includes("\\") ||
        name.split("/").some((part) => part.length === 0 || part === "." || part === ".."),
    )
  )
    throw new Error("invalid Moon authority input registry");
  return names as MoonAuthorityName[];
}
function timestampNs(value: string): bigint {
  const withoutZone = moonTimestamp.parse(value).replace(/Z$/, "");
  const [seconds, fraction = ""] = withoutZone.split(".");
  if (!seconds) throw new Error("missing Moon timestamp seconds");
  return BigInt(Date.parse(`${seconds}Z`)) * 1_000_000n + BigInt(fraction.padEnd(9, "0"));
}
function sameInputs(
  left: z.infer<typeof inputSha256>,
  right: z.infer<typeof inputSha256>,
): boolean {
  return moonAuthorityNames.every((name) => left[name] === right[name]);
}

function repositoryIdentity(root: string): { root: string; head: string } {
  const physicalRoot = fs.realpathSync(root);
  const environment = Object.fromEntries(
    Object.entries(process.env).filter(([name]) => !name.startsWith("GIT_")),
  );
  const git = Bun.spawnSync(
    ["git", "--no-replace-objects", "rev-parse", "--show-toplevel", "HEAD"],
    { cwd: physicalRoot, env: environment },
  );
  if (git.exitCode !== 0) throw new Error("current Git repository identity is unavailable");
  const [topLevel, currentHead, ...extra] = git.stdout.toString().trim().split(/\r?\n/);
  if (!topLevel || extra.length || fs.realpathSync(topLevel) !== physicalRoot)
    throw new Error("run Moon verification from the physical Git repository root");
  return { root: physicalRoot, head: head.parse(currentHead) };
}

export {
  authorityBytes,
  bytesSha256,
  repositoryIdentity,
  sameInputs,
  timestampNs,
  validatedMoonAuthorityNames,
};
