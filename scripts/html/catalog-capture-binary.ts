export { validateCatalogBinaryClosure } from "./catalog-capture-binary-closure";
export {
  assertCatalogBinaryProof,
  currentCatalogBuild,
  freezeCatalogBinary,
  resumeCatalogBinary,
} from "./catalog-capture-binary-lifecycle";
export {
  assertCatalogManifestBinaryProof,
  CATALOG_CAPTURE_SCHEMA,
} from "./catalog-capture-binary-manifest";

export interface CatalogBinaryProofRef {
  path: string;
  sha256: string;
}

export interface CatalogCurrentBuild {
  path: string;
  sha256: string;
  source: string;
  binarySha256: string;
}
