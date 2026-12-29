import fs from "node:fs";
import path from "node:path";
import type { z } from "zod";
import { validateCompletedReport } from "./harness-cli-action-reports";
import { bytesSha256, repositoryIdentity, sameInputs } from "./harness-cli-repository";
import { moonRunContract } from "./harness-cli-run-contract";
import { preflightContract, verificationRequest, verificationSuccess } from "./harness-cli-schema";

function validateRuntimeBundleCacheInputs(root: string, inputs: Record<string, unknown>): void {
  const requiredInputs = [
    ".moon/workspace.yml",
    "moon.yml",
    "package.json",
    "bun.lock",
    "Justfile",
    "scripts/runtime-bundles/runtime-bundle-tool-fingerprint.ts",
    "crates/katana-render-runtime/src/markdown/diagram_runtime/generated/mermaid-runtime.min.js",
    "crates/katana-render-runtime/src/markdown/diagram_runtime/generated/drawio-runtime.min.js",
    "crates/katana-render-runtime/src/markdown/diagram_runtime/generated/zenuml-runtime.min.js",
    "crates/katana-render-runtime/src/markdown/diagram_runtime/generated/mathjax-runtime.min.js",
    "crates/katana-render-runtime/src/markdown/diagram_runtime/generated/runtime-bundles.sha256",
    "crates/katana-render-runtime/src/renderer/backends/html_runtime/parser_body_onload.ts",
    "crates/katana-render-runtime/src/renderer/backends/html_runtime/parser_body_onload.js",
  ];
  if (requiredInputs.some((name) => !(name in inputs)))
    throw new Error("Moon cache hash manifest omits a required runtime bundle input");
  for (const [name, value] of Object.entries(inputs))
    validateRuntimeBundleCacheInput(root, name, value);
}

function validateRuntimeBundleCacheInput(root: string, name: string, value: unknown): void {
  if (
    name.startsWith("tmp/") ||
    name.startsWith(".moon/cache/") ||
    typeof value !== "string" ||
    !/^[0-9a-f]{64}$/.test(value)
  )
    throw new Error(`invalid or excluded Moon cache input: ${name}`);
  const current = path.resolve(root, name);
  if (
    !current.startsWith(`${root}${path.sep}`) ||
    path.relative(root, current).replaceAll(path.sep, "/") !== name ||
    !fs.existsSync(current)
  )
    throw new Error(`Moon cache input is missing: ${name}`);
  const real = fs.realpathSync(current);
  if (!real.startsWith(`${root}${path.sep}`) || !fs.lstatSync(current).isFile())
    throw new Error(`Moon cache input is not a repository file: ${name}`);
  if (bytesSha256(fs.readFileSync(current)) !== value)
    throw new Error(`Moon cache input changed: ${name}`);
}

function validateActualMoonReport(root: string, reportText: string, reportMtimeNs: bigint): void {
  const file = path.resolve(root, ".moon/cache/runReport.json");
  if (!file.startsWith(`${root}${path.sep}`) || !fs.existsSync(file))
    throw new Error("cached Moon report is not the current on-disk run report");
  const physical = fs.realpathSync(file);
  if (!physical.startsWith(`${root}${path.sep}`) || !fs.lstatSync(file).isFile())
    throw new Error("cached Moon report is not a repository file");
  if (!fs.readFileSync(file).equals(Buffer.from(reportText, "utf8")))
    throw new Error("cached Moon report bytes differ from the current on-disk run report");
  if (fs.statSync(file, { bigint: true }).mtimeNs !== reportMtimeNs)
    throw new Error("cached Moon report timestamp differs from the current on-disk run report");
}

export function verifyMoonRun(root: string, raw: unknown): z.infer<typeof verificationSuccess> {
  const request = verificationRequest.parse(raw);
  const contract = moonRunContract(root, request.entry);
  const preflight = preflightContract.parse(JSON.parse(request.preflightText));
  if (
    !sameInputs(request.inputSha256Before, request.inputSha256After) ||
    !sameInputs(request.inputSha256Before, contract.inputSha256) ||
    JSON.stringify(preflight.moonRunContract) !== JSON.stringify(contract)
  )
    throw new Error("Moon preflight or authority inputs changed");
  if (bytesSha256(Buffer.from(request.reportText, "utf-8")) !== request.reportSha256)
    throw new Error("Moon report bytes differ from their proof");
  const currentHead = repositoryIdentity(root).head;
  if (request.headBefore !== request.headAfter || request.headBefore !== currentHead)
    throw new Error("Git HEAD changed during Moon execution");
  const startedNs = BigInt(request.startedNs);
  const finishedNs = BigInt(request.finishedNs);
  const mtimeNs = BigInt(request.reportMtimeNs);
  if (finishedNs < startedNs || mtimeNs <= startedNs || mtimeNs > finishedNs)
    throw new Error("Moon report time is outside its invocation");
  // 重複キーはPythonのstrict_json境界で拒否し、ここでは型と意味を検査する。
  const report: unknown = JSON.parse(request.reportText);
  if (
    typeof report === "object" &&
    report !== null &&
    Array.isArray((report as { actions?: unknown }).actions) &&
    (report as { actions: unknown[] }).actions.some(
      (action) =>
        typeof action === "object" &&
        action !== null &&
        (action as { status?: unknown }).status === "cached" &&
        (action as { node?: { params?: { target?: unknown } } }).node?.params?.target ===
          "krr:runtime-bundle-check",
    )
  )
    validateActualMoonReport(
      repositoryIdentity(root).root,
      request.reportText,
      BigInt(request.reportMtimeNs),
    );
  validateCompletedReport(report, contract, repositoryIdentity(root).root, startedNs, finishedNs);
  return verificationSuccess.parse({
    schema: 1,
    status: "verified",
    reportSha256: request.reportSha256,
    inputSha256: contract.inputSha256,
    head: currentHead,
    startedNs: request.startedNs,
    finishedNs: request.finishedNs,
    reportMtimeNs: request.reportMtimeNs,
  });
}

export { validateRuntimeBundleCacheInputs };
