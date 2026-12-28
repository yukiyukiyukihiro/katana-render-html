import fs from "node:fs";
import path from "node:path";
import type { JsonValue } from "./dynamic-state";
import type { CatalogCase, CatalogMode, FeatureCatalog } from "./feature-catalog";

export function loadFeatureCatalog(
  catalogPath = "tests/fixtures/html/feature-catalog.json",
): FeatureCatalog {
  const value = JSON.parse(fs.readFileSync(path.resolve(catalogPath), "utf8")) as JsonValue;
  if (!isRecord(value) || value.schemaVersion !== 1 || value.threshold !== 99)
    throw new Error("invalid feature catalog schema or threshold");
  if (!isCatalogCaseArray(value.visualAspects) || !isCatalogCaseArray(value.scriptCases))
    throw new Error("invalid feature catalog case list");
  if (
    !isRecord(value.coveragePolicy) ||
    Object.values(value.coveragePolicy).some((flag) => typeof flag !== "boolean")
  )
    throw new Error("invalid feature catalog coverage policy");
  const policy = value.coveragePolicy;
  for (const flag of [
    "representativeSamplesAreInsufficient",
    "unmappedFixtureIsFailure",
    "unrunCaseIsFailure",
    "unsupportedIsUnverified",
  ]) {
    if (policy[flag] !== true) throw new Error(`missing or weakened coverage policy: ${flag}`);
  }
  if (policy.wptFullConformanceClaim !== false)
    throw new Error("WPT conformance claim is forbidden");
  return {
    schemaVersion: 1,
    threshold: 99,
    visualAspects: parseCases(value.visualAspects, "visual"),
    scriptCases: parseCases(value.scriptCases, "script"),
    coveragePolicy: {
      representativeSamplesAreInsufficient: true,
      unmappedFixtureIsFailure: true,
      unrunCaseIsFailure: true,
      unsupportedIsUnverified: true,
      wptFullConformanceClaim: false,
    },
  };
}

export function isRecord(value: JsonValue | undefined): value is { [key: string]: JsonValue } {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isCatalogCaseArray(value: JsonValue | undefined): value is JsonValue[] {
  return (
    Array.isArray(value) &&
    value.every((entry) => {
      if (
        !isRecord(entry) ||
        typeof entry.id !== "string" ||
        typeof entry.fixture !== "string" ||
        (entry.mode !== "visual" && entry.mode !== "script") ||
        !Array.isArray(entry.features) ||
        entry.features.length === 0 ||
        entry.features.some((feature) => typeof feature !== "string")
      )
        return false;
      return entry.mode !== "script" || typeof entry.expectedStateId === "string";
    })
  );
}

function parseCases(entries: JsonValue[], mode: CatalogMode): CatalogCase[] {
  return entries.map((entry) => {
    if (
      !isRecord(entry) ||
      entry.mode !== mode ||
      typeof entry.id !== "string" ||
      typeof entry.fixture !== "string"
    )
      throw new Error("catalog case mode differs");
    const features = stringList(entry.features);
    const boundaryStates =
      entry.boundaryStates === undefined ? [] : stringList(entry.boundaryStates);
    if (entry.id.length === 0 || entry.fixture.length === 0)
      throw new Error("empty catalog case identity");
    return {
      id: entry.id,
      fixture: entry.fixture,
      mode,
      features,
      boundaryStates,
      ...(typeof entry.expectedStateId === "string"
        ? { expectedStateId: entry.expectedStateId }
        : {}),
    };
  });
}

function stringList(value: JsonValue | undefined): string[] {
  if (!Array.isArray(value)) throw new Error("catalog string list required");
  return value.map((item) => {
    if (typeof item !== "string" || item.length === 0) throw new Error("invalid catalog string");
    return item;
  });
}
