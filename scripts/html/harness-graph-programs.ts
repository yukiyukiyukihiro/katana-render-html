import { createHash } from "node:crypto";

export const REVIEWED_SWC_VERSION = "1.16.30";

// レビュー済みunit全体だけを識別し、test名や動的binaryそのものを許可条件にしない。
const NATIVE_UNIT_PROGRAM = {
  wrapper: "scripts/mermaid/native-cli-process.ts",
  wrapperSourceSha256: "b78db7b249eeda045f8fb8784e0441fbafb060db41d5516bfdf44455b806f8f1",
  wrapperAstSha256: "c67d46e919b9c227a78b1f5de6f406035ad2d9597859de21da02cf7a50200430",
  caller: "scripts/mermaid/native-cli-process_test.ts",
  callerSourceSha256: "aab01ce01af2d99be294032112a0e61fb3926c84928b0a0865600cd6596d1c0f",
  callerAstSha256: "35a7bd9aa284fdc3a94f0fe7aab8f793c3b5ccd75a5e230703c4b22d15e5c93f",
  swcVersion: REVIEWED_SWC_VERSION,
};

// 呼出し回数だけでは別binaryや別programも通るため、実行する既知のunit本文を束縛する。
const NATIVE_BATCH_UNIT_CALLER = {
  path: "scripts/mermaid/native-render-batch_test.ts",
  sourceSha256: "938d5ad164767699af00ad59abc1f123d58372fe471ec064af8ff5c040d31f95",
};

const RUNTIME_ASSET_COMPRESSOR_UNIT_PROGRAM = {
  caller: "scripts/runtime-assets/runtime-package-asset-compressor_test.ts",
  callerSourceSha256: "375c606972ae3a9d171bc12a85126ff141d7166c82961a89d9183f9699b963c8",
  callerAstSha256: "cfb2244d45095e84c5652d7ac598d45b5b71196f5171b9663c9442348d59cf89",
  wrapper: "scripts/runtime-assets/runtime-package-asset-compressor.ts",
  wrapperSourceSha256: "5f66e8d22affb5eb8f6a774c0997cdb73eb5098b446f3221f1d41580c9304763",
  wrapperAstSha256: "facb42c2ca1db74898ccd2a494b427c4ba499316f745ab6f835635d51235744f",
  swcVersion: REVIEWED_SWC_VERSION,
};

const CHROME_FONT_IDENTITY_PROBE_IMPORTERS: readonly string[] = [
  "scripts/html/fidelity-acceptance-cli.ts",
  "scripts/html/visual-state-fidelity_test.ts",
  "scripts/html/dynamic-fidelity_test.ts",
  "scripts/html/feature-catalog_test.ts",
];

const CHROME_FONT_IDENTITY_PROBE = {
  module: "scripts/html/visual-state-fidelity.ts",
  importers: CHROME_FONT_IDENTITY_PROBE_IMPORTERS,
  functionName: "runChromeFontIdentityProbe",
  functionAstSha256: "c267370fec379e37b093c1731fffa134fabec63260763ce53ca6a9246ed6b4bf",
  swcVersion: REVIEWED_SWC_VERSION,
} as const;

function sourceDigest(source: string): string {
  return createHash("sha256").update(source).digest("hex");
}

function canonicalNativeUnitAstDigest(
  module: unknown,
  extraOmittedKeys: readonly string[] = [],
  normalizeSpreadPosition = false,
): string {
  const omittedKeys = new Set(["span", "ctxt", "bodyCtxt", "raw", ...extraOmittedKeys]);
  return sourceDigest(
    JSON.stringify(module, (key: string, value: unknown) =>
      omittedKeys.has(key)
        ? undefined
        : normalizeSpreadPosition && key === "spread" && value !== null
          ? true
          : value,
    ),
  );
}

// 実queryとsafeFileのレビュー済みASTに限定する。変更時は同じ境界の再レビューが必要。

export {
  CHROME_FONT_IDENTITY_PROBE,
  canonicalNativeUnitAstDigest,
  NATIVE_BATCH_UNIT_CALLER,
  NATIVE_UNIT_PROGRAM,
  RUNTIME_ASSET_COMPRESSOR_UNIT_PROGRAM,
  sourceDigest,
};
