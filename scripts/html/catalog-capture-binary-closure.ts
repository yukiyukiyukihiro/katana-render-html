import fs from "node:fs";
import path from "node:path";
import {
  assertCatalogManifestBinaryProof,
  type BinaryFileResolver,
  liveBinaryFile,
} from "./catalog-capture-binary-manifest";
import { sha256File } from "./reference-capture";

interface ClosureFile {
  path: string;
  sha256: string;
  payloadPath: string;
}

function closureRecord(value: unknown): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value))
    throw new Error("catalog closure record is invalid");
  return value as Record<string, unknown>;
}

function closureFiles(value: unknown): Map<string, ClosureFile> {
  if (!Array.isArray(value) || value.length < 4 || value.length > 5)
    throw new Error("catalog closure file count differs");
  const files = new Map<string, ClosureFile>();
  for (const item of value) {
    const row = closureRecord(item);
    if (
      Object.keys(row).sort().join(",") !== "path,payloadPath,sha256" ||
      typeof row.path !== "string" ||
      !(path.posix.isAbsolute(row.path) || path.win32.isAbsolute(row.path)) ||
      typeof row.sha256 !== "string" ||
      !/^[a-f0-9]{64}$/u.test(row.sha256) ||
      typeof row.payloadPath !== "string" ||
      !path.isAbsolute(row.payloadPath) ||
      files.has(row.path)
    )
      throw new Error("catalog closure file pin is invalid");
    files.set(row.path, { path: row.path, sha256: row.sha256, payloadPath: row.payloadPath });
  }
  return files;
}

export function validateCatalogBinaryClosure(requestPath: string): Record<string, unknown> {
  if (!path.isAbsolute(requestPath) || fs.realpathSync(requestPath) !== requestPath)
    throw new Error("catalog closure request must be canonical");
  const requestSha256 = sha256File(requestPath);
  const request = closureRecord(JSON.parse(fs.readFileSync(requestPath, "utf8")));
  if (
    Object.keys(request).sort().join(",") !== "files,manifest,schema" ||
    request.schema !== "krr-html84-binary-closure-request-v1"
  )
    throw new Error("catalog closure request differs");
  const manifest = closureRecord(request.manifest);
  if (
    Object.keys(manifest).sort().join(",") !== "path,sha256" ||
    typeof manifest.path !== "string" ||
    typeof manifest.sha256 !== "string"
  )
    throw new Error("catalog closure manifest pin differs");
  const files = closureFiles(request.files);
  const used = new Set<string>();
  const resolve: BinaryFileResolver = (logical, sha) => {
    const file = files.get(logical);
    if (!file || file.sha256 !== sha) throw new Error("catalog closure file missing or differs");
    used.add(logical);
    return liveBinaryFile(file.payloadPath, sha);
  };
  const captured = closureRecord(
    JSON.parse(fs.readFileSync(resolve(manifest.path, manifest.sha256), "utf8")),
  );
  assertCatalogManifestBinaryProof(captured, resolve);
  if (used.size !== files.size || sha256File(requestPath) !== requestSha256)
    throw new Error("catalog closure contains unused files or changed request");
  return { schema: "krr-html84-binary-closure-result-v1", requestSha256, manifest };
}
