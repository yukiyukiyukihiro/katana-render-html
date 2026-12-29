import { randomUUID } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import type { JsonValue } from "./dynamic-state";
import { assertExpectedInputSha, sha256File } from "./reference-capture";
import { type TocEntry, validateTocEntries } from "./toc-fidelity";

export function runTocProbe(
  binary: string,
  input: string,
  output: string,
  viewport: { width: number; height: number },
  expectedHtmlSha256: string,
  expectedBinarySha256: string,
): TocEntry[] {
  if (sha256File(binary) !== expectedBinarySha256)
    throw new Error("TOC probe binary changed during capture");
  const nonce = randomUUID();
  const result = Bun.spawnSync(
    [binary, "writes_fixture_toc_diagnostic_when_requested", "--nocapture"],
    {
      env: {
        ...process.env,
        KRR_HTML_TOC_DIAGNOSTIC_INPUT: input,
        KRR_HTML_TOC_DIAGNOSTIC_OUTPUT: output,
        KRR_HTML_TOC_DIAGNOSTIC_WIDTH: String(viewport.width),
        KRR_HTML_TOC_DIAGNOSTIC_HEIGHT: String(viewport.height),
        KRR_HTML_TOC_DIAGNOSTIC_SCALE: "1",
        KRR_HTML_TOC_DIAGNOSTIC_NONCE: nonce,
      },
    },
  );
  if (result.exitCode !== 0)
    throw new Error(`TOC probe failed: ${new TextDecoder().decode(result.stderr)}`);
  if (sha256File(binary) !== expectedBinarySha256)
    throw new Error("TOC probe binary changed during capture");
  assertExpectedInputSha(expectedHtmlSha256, sha256File(input));
  const value: JsonValue = JSON.parse(
    fs.readFileSync(path.join(output, "toc-report.json"), "utf8"),
  );
  if (typeof value !== "object" || value === null) throw new Error("Invalid TOC report");
  const report = value as Record<string, JsonValue>;
  if (report.executionNonce !== nonce) throw new Error("Stale TOC execution report");
  if (!new TextDecoder().decode(result.stdout).includes("test result: ok. 1 passed")) {
    throw new Error("TOC runtime diagnostic did not execute exactly one test");
  }
  if (typeof report.htmlSha256 !== "string") throw new Error("Missing TOC source hash");
  assertExpectedInputSha(expectedHtmlSha256, report.htmlSha256);
  const reportedViewport = report.viewport;
  if (typeof reportedViewport !== "object" || reportedViewport === null)
    throw new Error("Missing TOC viewport");
  const dimensions = reportedViewport as Record<string, JsonValue>;
  if (
    dimensions.width !== viewport.width ||
    dimensions.height !== viewport.height ||
    dimensions.scale !== 1
  ) {
    throw new Error("TOC capture viewport differs");
  }
  if (report.entries === undefined) throw new Error("Missing TOC entries");
  return validateTocEntries(report.entries);
}

function runtimeTestExecutable(value: JsonValue): string | undefined {
  if (typeof value !== "object" || value === null) return undefined;
  const report = value as Record<string, JsonValue>;
  if (report.reason !== "compiler-artifact" || typeof report.executable !== "string")
    return undefined;
  if (typeof report.target !== "object" || report.target === null) return undefined;
  if (typeof report.profile !== "object" || report.profile === null) return undefined;
  const target = report.target as Record<string, JsonValue>;
  const profile = report.profile as Record<string, JsonValue>;
  if (target.name !== "katana_render_html" || profile.test !== true) return undefined;
  if (!Array.isArray(target.kind) || !target.kind.includes("lib")) return undefined;
  return report.executable;
}

function buildReportExecutables(reportPath: string): string[] {
  return fs
    .readFileSync(reportPath, "utf8")
    .split(/\r?\n/)
    .filter(Boolean)
    .map((line) => runtimeTestExecutable(JSON.parse(line) as JsonValue))
    .filter((candidate): candidate is string => candidate !== undefined);
}

function onlyBuildExecutable(candidates: string[]): string {
  if (candidates.length !== 1 || !candidates[0])
    throw new Error("Expected one katana-render-html test executable");
  return candidates[0];
}

export function tocBinaryPathFromBuildReport(reportPath: string): string {
  const executable = onlyBuildExecutable(buildReportExecutables(reportPath));
  if (!path.posix.isAbsolute(executable) && !path.win32.isAbsolute(executable))
    throw new Error("Expected an absolute katana-render-html test executable");
  return executable;
}

export function tocBinaryFromBuildReport(reportPath: string): string {
  return onlyBuildExecutable(
    buildReportExecutables(reportPath)
      .map((candidate) => path.resolve(candidate))
      .filter((candidate) => fs.existsSync(candidate) && fs.statSync(candidate).isFile()),
  );
}
