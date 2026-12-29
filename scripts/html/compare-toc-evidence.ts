import fs from "node:fs";
import { compareViewport, validateManifest } from "./compare-toc-evidence-manifest";
import { options } from "./compare-toc-evidence-options";
import { sha256File } from "./reference-capture";

function main(): void {
  const config = options(Bun.argv);
  if (!fs.existsSync(config.binaryPath) || fs.lstatSync(config.binaryPath).isSymbolicLink())
    throw new Error(`missing or symlinked binary: ${config.binaryPath}`);
  if (sha256File(config.binaryPath) !== config.binarySha256) throw new Error("binary SHA mismatch");
  const manifest = validateManifest(config);
  const reports = [1280, 960, 620].map((width) => compareViewport(width, config));
  const rows = reports.flatMap((report) => report.rows);
  const failures = reports.flatMap((report) => report.failures);
  const sourceSha256s = [...new Set(rows.map((row) => row.sourceSha256))];
  if (sourceSha256s.length !== 1) throw new Error("source SHA differs across viewports");
  const report = {
    kind: "known-red-regression",
    acceptance: false,
    performanceVerified: false,
    krrBinarySha256: config.binarySha256,
    actualBinarySha256: sha256File(config.binaryPath),
    manifestPath: config.manifestPath,
    manifestSha256: sha256File(config.manifestPath),
    binaryPath: config.binaryPath,
    binaryShaVerified: true,
    sourceSha256s,
    sourceShaVerified: true,
    tocInventoryComplete: rows.length === 48,
    manifestBound: manifest.caseCount === 3,
    count: rows.length,
    failures,
    results: rows,
  };
  fs.writeFileSync(config.output, `${JSON.stringify(report, null, 2)}\n`);
  console.log(
    JSON.stringify({ count: rows.length, failures: failures.length, output: config.output }),
  );
}

if (import.meta.main) main();
