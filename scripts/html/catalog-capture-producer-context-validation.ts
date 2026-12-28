import type { FileRecord } from "katana-render-validation/native-build/file-records";
import { isFontEnvironment } from "katana-render-validation/native-build/font-environment";
import type { RuntimeBundleToolFingerprint } from "katana-render-validation/native-build/runtime-bundle-tool-fingerprint";
import type { CatalogCaptureProducerContext } from "./catalog-capture-producer-context";

export function isContext(value: unknown): value is CatalogCaptureProducerContext {
  if (typeof value !== "object" || value === null) return false;
  const record = value as Record<string, unknown>;
  const source = record.sourceManifest as Record<string, unknown> | null;
  const osInfo = record.os as Record<string, unknown> | null;
  return (
    record.schema === "krr-html84-capture-producer-context-v1" &&
    (record.role === "before" || record.role === "after") &&
    typeof record.sourceManifest === "object" &&
    source !== null &&
    typeof source?.path === "string" &&
    /^[0-9a-f]{64}$/.test(String(source.sha256)) &&
    /^[0-9a-f]{64}$/.test(String(source.digest)) &&
    isTools(record.tools) &&
    Array.isArray(record.playwrightFiles) &&
    record.playwrightFiles.every(isFileRecord) &&
    osInfo !== null &&
    typeof osInfo?.release === "string" &&
    typeof osInfo?.version === "string" &&
    isFontEnvironment(record.fontEnvironment)
  );
}

function isFileRecord(value: unknown): value is FileRecord {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const record = value as Record<string, unknown>;
  return (
    typeof record.path === "string" &&
    /^[0-9a-f]{64}$/.test(String(record.sha256)) &&
    typeof record.size === "number" &&
    Number.isSafeInteger(record.size) &&
    record.size >= 0
  );
}

function isTools(value: unknown): value is RuntimeBundleToolFingerprint {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const tools = value as Record<string, unknown>;
  if (
    tools.schema !== "krr-runtime-bundle-tool-fingerprint-v1" ||
    typeof tools.platform !== "string" ||
    typeof tools.arch !== "string" ||
    !Array.isArray(tools.environment)
  )
    return false;
  const identities = tools.tools;
  if (typeof identities !== "object" || identities === null || Array.isArray(identities))
    return false;
  const identityRecord = identities as Record<string, unknown>;
  if (
    !isToolIdentity(identityRecord.bun) ||
    !isToolIdentity(identityRecord.just) ||
    !isToolIdentity(identityRecord.node) ||
    !isToolIdentity(identityRecord.bash) ||
    !isToolIdentity(identityRecord.moon, ["wrapperSha256", "utilsSha256", "packageSha256"])
  )
    return false;
  return tools.environment.every((entry) => {
    if (typeof entry !== "object" || entry === null || Array.isArray(entry)) return false;
    const environment = entry as Record<string, unknown>;
    return (
      typeof environment.name === "string" && /^[0-9a-f]{64}$/.test(String(environment.valueSha256))
    );
  });
}

function isToolIdentity(value: unknown, extraKeys: string[] = []): boolean {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const identity = value as Record<string, unknown>;
  return (
    typeof identity.version === "string" &&
    /^[0-9a-f]{64}$/.test(String(identity.executableSha256)) &&
    extraKeys.every((key) => /^[0-9a-f]{64}$/.test(String(identity[key])))
  );
}
