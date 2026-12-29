export {
  catalogFontAcceptance,
  compareCatalogFontFaces,
  compareChromiumFontInstancesToLayoutRuns,
  compareChromiumFontInstanceToLayoutRuns,
} from "./catalog-font-equivalence-comparison";

export interface FontEquivalenceResult {
  established: boolean;
  reason: string | null;
}

export interface CatalogFontAcceptanceResult {
  acceptance: boolean;
  fontIdentityEquivalence: "established" | "not-established";
}

export type FontInstanceVariation = ReadonlyArray<readonly [number, number]>;

export interface FontInstanceSetDifference {
  chromeCount: number;
  krrCount: number;
  groups: {
    faceOrdinal: number;
    faceIndex: number;
    chromeOnly: ReadonlyArray<FontInstanceVariation>;
    krrOnly: ReadonlyArray<FontInstanceVariation>;
  }[];
  truncated: boolean;
}
