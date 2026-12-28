import path from "node:path";
import { compareEntry, entryFailures } from "./compare-toc-evidence-entries";
import { type Options, read } from "./compare-toc-evidence-options";
import {
  sameDestinations,
  strictFile,
  text,
  uniqueEntries,
  viewportValue,
} from "./compare-toc-evidence-values";
import { type JsonValue, jsonRecords } from "./dynamic-state";
import { type ScoreReport, sha256File } from "./reference-capture";

export function validateManifest(config: Options): { caseCount: number } {
  const manifest = read(config.manifestPath);
  if (manifest.kind !== "toc_pointer_diagnostic") throw new Error("invalid TOC manifest kind");
  if (text(manifest.source_html_sha256) !== text(readReportSource(config, 1280).htmlSha256))
    throw new Error("TOC manifest source SHA mismatch");
  const runtime = record(manifest.runtime_binary, "runtime binary");
  if (
    text(runtime.sha256) !== config.binarySha256 ||
    path.resolve(text(runtime.path)) !== config.binaryPath
  )
    throw new Error("TOC manifest binary mismatch");
  if (sha256File(path.resolve(text(runtime.path))) !== text(runtime.sha256))
    throw new Error("TOC manifest binary SHA mismatch");
  const cases = jsonRecords(manifest.cases, "TOC manifest cases");
  if (cases.length !== 3) throw new Error("TOC manifest viewport inventory mismatch");
  const requiredReports = new Set(
    [1280, 960, 620].map((width) =>
      path.join(config.krrRoot, `${config.krrPrefix}-${width}`, "toc-report.json"),
    ),
  );
  for (const entry of cases) {
    const reportPath = path.resolve(text(entry.report));
    if (!requiredReports.delete(reportPath))
      throw new Error(`unexpected or duplicate TOC report: ${reportPath}`);
    if (sha256File(reportPath) !== text(entry.report_sha256))
      throw new Error(`TOC report SHA mismatch: ${reportPath}`);
    if (entry.entries !== 16) throw new Error("TOC manifest entry count mismatch");
  }
  return { caseCount: cases.length };
}

function readReportSource(config: Options, width: number): { [key: string]: JsonValue } {
  return read(
    path.join(config.chromeRoot, `${config.chromePrefix}-${width}`, "scroll-coverage.json"),
  );
}

function record(value: JsonValue | undefined, name: string): { [key: string]: JsonValue } {
  if (typeof value !== "object" || value === null || Array.isArray(value))
    throw new Error(`invalid ${name}`);
  return value;
}

export function compareViewport(
  width: number,
  config: Options,
): { rows: ReturnType<typeof compareEntry>[]; failures: string[] } {
  const krr = read(path.join(config.krrRoot, `${config.krrPrefix}-${width}`, "toc-report.json"));
  const chrome = read(
    path.join(config.chromeRoot, `${config.chromePrefix}-${width}`, "scroll-coverage.json"),
  );
  const { viewport, krrEntries, chromeEntries } = validateViewport(width, krr, chrome);
  const rows: ReturnType<typeof compareEntry>[] = [];
  const failures: string[] = [];
  const scores = new Map<string, ScoreReport>();
  for (const entry of krrEntries.values()) {
    const destination = text(entry.destination);
    const reference = chromeEntries.get(destination);
    if (!reference) throw new Error(`missing Chrome entry: ${width}/${destination}`);
    const row = compareEntry(width, viewport, krr, entry, reference, destination, scores);
    rows.push(row);
    failures.push(...entryFailures(row, destination));
  }
  return { rows, failures };
}

function validateViewport(
  width: number,
  krr: { [key: string]: JsonValue },
  chrome: { [key: string]: JsonValue },
): {
  viewport: { width: number; height: number; scale: number };
  krrEntries: Map<string, { [key: string]: JsonValue }>;
  chromeEntries: Map<string, { [key: string]: JsonValue }>;
} {
  if (krr.htmlSha256 !== chrome.htmlSha256) throw new Error(`source fixture mismatch: ${width}`);
  const viewport = viewportValue(krr.viewport);
  const chromeViewport = viewportValue(chrome.viewport);
  if (viewport.width !== chromeViewport.width || viewport.height !== chromeViewport.height)
    throw new Error(`viewport mismatch: ${width}`);
  if (
    !Number.isFinite(viewport.scale) ||
    viewport.scale <= 0 ||
    viewport.scale !== chromeViewport.scale
  )
    throw new Error(`viewport scale mismatch: ${width}`);
  const krrEntries = uniqueEntries(jsonRecords(krr.entries, "KRR entries"), width, "KRR");
  const chromeEntries = uniqueEntries(
    jsonRecords(chrome.toc, "Chrome TOC entries"),
    width,
    "Chrome",
  );
  if (krrEntries.size !== chromeEntries.size || krrEntries.size !== 16)
    throw new Error(`TOC inventory mismatch: ${width}`);
  if (!sameDestinations(krrEntries, chromeEntries))
    throw new Error(`TOC destinations mismatch: ${width}`);
  const sourcePath = strictFile(chrome.htmlPath, "source HTML");
  if (
    sha256File(sourcePath) !== text(chrome.htmlSha256) ||
    sha256File(sourcePath) !== text(krr.htmlSha256)
  )
    throw new Error(`source HTML SHA mismatch: ${width}`);
  return { viewport, krrEntries, chromeEntries };
}
