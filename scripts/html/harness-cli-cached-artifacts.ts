import fs from "node:fs";
import path from "node:path";
import type { z } from "zod";
import { validateRuntimeBundleCacheInputs } from "./harness-cli-fingerprint";
import { record } from "./harness-cli-inventory";
import { validateNativeCoverageReceipt } from "./harness-cli-native-coverage";
import type { completedReport, MoonRunContract, MoonTaskAction } from "./harness-cli-report-shape";
import { bytesSha256, timestampNs } from "./harness-cli-repository";
import {
  runtimeBundleFingerprintScript,
  runtimeBundleToolFingerprint,
  sha256,
} from "./harness-cli-schema";

function validateNativeCachedProducers(
  root: string,
  actions: Map<string, MoonTaskAction>,
  producers: Set<"root" | "performance">,
): void {
  if (producers.size === 0) return;
  if (actions.get("krr:coverage")?.status !== "passed")
    throw new Error("cached native coverage requires an uncached aggregate validation");
  for (const producer of producers) validateNativeCoverageReceipt(root, producer);
}

function validateReportDependencyOrder(
  tasks: MoonRunContract["tasks"],
  actions: Map<string, MoonTaskAction>,
): void {
  for (const [name, task] of Object.entries(tasks)) {
    const consumer = actions.get(`krr:${name}`);
    if (!consumer) throw new Error(`missing Moon consumer: ${name}`);
    for (const dependency of task.deps) {
      const parent = actions.get(`krr:${dependency}`);
      if (!parent || timestampNs(parent.finishedAt) > timestampNs(consumer.startedAt))
        throw new Error(`Moon dependency order changed: ${dependency} -> ${name}`);
    }
  }
}

function validateReportTargetSet(
  report: z.infer<typeof completedReport>,
  targets: string[],
  selected: string,
): void {
  if (
    Object.keys(report.context.targetStates).sort().join("\0") !== targets.join("\0") ||
    report.context.initialTargets[0] !== selected ||
    report.context.primaryTargets[0] !== selected
  )
    throw new Error("Moon target states differ from the selected closure");
}

function validateRuntimeBundleCacheManifest(root: string, taskHash: string): void {
  const relative = `.moon/cache/blobs/${taskHash.slice(0, 2)}/${taskHash.slice(2)}`;
  const file = path.resolve(root, relative);
  if (!file.startsWith(`${root}${path.sep}`) || !fs.existsSync(file))
    throw new Error("Moon cache hash manifest is unavailable");
  const physical = fs.realpathSync(file);
  if (!physical.startsWith(`${root}${path.sep}`) || !fs.lstatSync(file).isFile())
    throw new Error("Moon cache hash manifest is not a repository file");
  const manifest = validateRuntimeBundleCacheBlob(fs.readFileSync(file), taskHash);
  validateRuntimeBundleCacheInputs(root, record(manifest.inputs));
}

export function validateRuntimeBundleCacheBlob(
  bytes: Uint8Array,
  taskHash: string,
): Record<string, unknown> {
  if (bytesSha256(bytes) !== sha256.parse(taskHash))
    throw new Error("Moon hash manifest content hash differs from task hash");
  const text = new TextDecoder("utf-8", { fatal: true }).decode(bytes);
  return validateRuntimeBundleCacheArray(JSON.parse(text));
}

export function validateRuntimeBundleCacheArray(raw: unknown): Record<string, unknown> {
  if (!Array.isArray(raw) || raw.length !== 2) throw new Error("unknown Moon hash manifest shape");
  const manifest = record(raw[0]);
  validateRuntimeBundleCacheManifestBinding(manifest);
  validateRuntimeBundleCheckFingerprint(raw[1]);
  return manifest;
}

function validateRuntimeBundleCheckFingerprint(raw: unknown): void {
  const binding = record(raw);
  if (Object.keys(binding).join("\0") !== "checks")
    throw new Error("unknown Moon task check fingerprint fields");
  const checks = record(binding.checks);
  if (Object.keys(checks).join("\0") !== runtimeBundleFingerprintScript)
    throw new Error("Moon task check fingerprint binding changed");
  const output = record(checks[runtimeBundleFingerprintScript]);
  if (Object.keys(output).join("\0") !== "stdout" || typeof output.stdout !== "string")
    throw new Error("Moon task check fingerprint output changed");
  runtimeBundleToolFingerprint.parse(JSON.parse(output.stdout));
}

function validateRuntimeBundleCacheManifestBinding(manifest: Record<string, unknown>): void {
  const expectedKeys = [
    "args",
    "command",
    "deps",
    "env",
    "inputEnv",
    "inputs",
    "outputs",
    "projectDeps",
    "target",
    "toolchains",
    "version",
  ];
  if (Object.keys(manifest).sort().join("\0") !== expectedKeys.sort().join("\0"))
    throw new Error("unknown Moon hash manifest fields");
  if (
    manifest.command !== "just" ||
    JSON.stringify(manifest.args) !== JSON.stringify(["runtime-bundle-check"]) ||
    JSON.stringify(manifest.deps) !== "{}" ||
    JSON.stringify(manifest.env) !== "{}" ||
    JSON.stringify(manifest.inputEnv) !== "{}" ||
    JSON.stringify(manifest.outputs) !== "[]" ||
    JSON.stringify(manifest.projectDeps) !== "[]" ||
    manifest.target !== "krr:runtime-bundle-check" ||
    JSON.stringify(manifest.toolchains) !== JSON.stringify(["system"]) ||
    manifest.version !== "3"
  )
    throw new Error("Moon hash manifest task binding changed");
}

export {
  validateNativeCachedProducers,
  validateReportDependencyOrder,
  validateReportTargetSet,
  validateRuntimeBundleCacheManifest,
};
