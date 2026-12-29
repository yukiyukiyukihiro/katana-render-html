import fs from "node:fs";
import { assertCatalogBinaryProof } from "./catalog-capture-binary-lifecycle";
import { sha256File } from "./reference-capture";
import { tocBinaryPathFromBuildReport } from "./toc-fidelity";

export const CATALOG_CAPTURE_SCHEMA = "krr-html84-catalog-captures-v2";

export type BinaryFileResolver = (logicalPath: string, sha256: string) => string;

export function liveBinaryFile(logicalPath: string, sha256: string): string {
  if (fs.realpathSync(logicalPath) !== logicalPath || sha256File(logicalPath) !== sha256)
    throw new Error("catalog binary file differs");
  return logicalPath;
}

export function assertCatalogManifestBinaryProof(
  manifest: Record<string, unknown>,
  resolve: BinaryFileResolver = liveBinaryFile,
): void {
  const ref = manifest.binaryProof;
  if (
    manifest.schema !== CATALOG_CAPTURE_SCHEMA ||
    typeof manifest.binaryPath !== "string" ||
    typeof manifest.binarySha256 !== "string" ||
    !/^[a-f0-9]{64}$/u.test(manifest.binarySha256) ||
    typeof ref !== "object" ||
    ref === null ||
    Array.isArray(ref)
  )
    throw new Error("catalog capture v2 binary proof is required");
  const value = ref as Record<string, unknown>;
  if (
    Object.keys(value).sort().join(",") !== "path,sha256" ||
    typeof value.path !== "string" ||
    typeof value.sha256 !== "string" ||
    !/^[a-f0-9]{64}$/u.test(value.sha256)
  )
    throw new Error("catalog capture binary proof reference differs");
  assertCatalogBinaryProof(
    { path: value.path, sha256: value.sha256 },
    manifest.binaryPath,
    manifest.binarySha256,
    resolve,
  );
  assertCatalogCurrentBuild(manifest.currentBuild, manifest.binarySha256, resolve);
}

function assertCatalogCurrentBuild(
  value: unknown,
  binarySha256: string,
  resolve: BinaryFileResolver,
): void {
  if (typeof value !== "object" || value === null || Array.isArray(value))
    throw new Error("catalog current build is invalid");
  const build = value as Record<string, unknown>;
  if (
    Object.keys(build).sort().join(",") !== "binarySha256,path,sha256,source" ||
    typeof build.path !== "string" ||
    typeof build.sha256 !== "string" ||
    typeof build.source !== "string" ||
    build.binarySha256 !== binarySha256 ||
    tocBinaryPathFromBuildReport(resolve(build.path, build.sha256)) !== build.source
  )
    throw new Error("catalog current build binding differs");
}
