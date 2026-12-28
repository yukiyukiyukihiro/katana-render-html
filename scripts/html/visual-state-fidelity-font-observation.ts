import path from "node:path";
import type { JsonValue } from "./dynamic-state";
import type {
  ChromeFontIdentityCapture,
  ChromeFontObservation,
  ChromeSelectedFont,
} from "./visual-state-fidelity-font-request";

export function jsonRecord(value: JsonValue | undefined, label: string): Record<string, JsonValue> {
  if (typeof value !== "object" || value === null || Array.isArray(value))
    throw new Error(`${label} is not an object`);
  return value;
}

export function jsonSelectedFonts(value: JsonValue | undefined): ChromeSelectedFont[] {
  if (!Array.isArray(value)) throw new Error("Chrome font identity observations are missing");
  return value.map((font) => {
    const row = jsonRecord(font, "Chrome selected font");
    if (
      typeof row.familyName !== "string" ||
      typeof row.postScriptName !== "string" ||
      typeof row.glyphCount !== "number" ||
      typeof row.isCustomFont !== "boolean"
    )
      throw new Error("Chrome selected font is incomplete");
    return {
      familyName: row.familyName,
      postScriptName: row.postScriptName,
      glyphCount: row.glyphCount,
      isCustomFont: row.isCustomFont,
    };
  });
}

export function jsonResourceFiles(
  value: JsonValue | undefined,
): ChromeFontIdentityCapture["resourceFiles"] {
  if (!Array.isArray(value)) throw new Error("Chrome resource file observations are missing");
  return value.map((resource) => {
    const row = jsonRecord(resource, "Chrome resource body");
    if (
      typeof row.url !== "string" ||
      typeof row.bodyPath !== "string" ||
      typeof row.bytesSha256 !== "string" ||
      row.loaded !== true
    )
      throw new Error("Chrome resource body is incomplete");
    return {
      url: row.url,
      bodyPath: path.resolve(row.bodyPath),
      bytesSha256: row.bytesSha256,
    };
  });
}

export function fontObservationJson(observation: ChromeFontObservation): JsonValue {
  return {
    status: observation.unknownReasons.length === 0 ? "observed" : "unknown",
    selectedFonts: observation.selectedFonts as unknown as JsonValue,
    unknownReasons: observation.unknownReasons,
  };
}
