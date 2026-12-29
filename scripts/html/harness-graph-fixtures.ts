import { parseSync } from "@swc/core";
import { astNodes, identifierKey } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import { defaultImportBinding } from "./harness-graph-import-bindings";
import { canonicalNativeUnitAstDigest } from "./harness-graph-programs";
import { importKey, unchangedParameter } from "./harness-graph-syntax";
import { object } from "./harness-graph-values";

function reviewedFixtureVariables(
  nodes: readonly Record<string, unknown>[],
  units: Readonly<Record<string, string>>,
): Record<string, unknown>[] | undefined {
  const selected: Record<string, unknown>[] = [];
  for (const [name, digest] of Object.entries(units)) {
    const declarations = nodes.filter(
      (node) => node.type === "VariableDeclarator" && object(node.id)?.value === name,
    );
    const declaration = declarations[0];
    if (
      declarations.length !== 1 ||
      !declaration ||
      canonicalNativeUnitAstDigest(declaration, [], true) !== digest
    )
      return undefined;
    selected.push(declaration);
  }
  return selected;
}

// scratchへ実ファイルを複製する既存producerと、その同じpathをimportするconsumerを一組で拘束する。
function semanticFixtureImports(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): Map<Record<string, unknown>, string[]> {
  const result = new Map<Record<string, unknown>, string[]>();
  if (context?.name !== "scripts/runtime-bundles/runtime-unused-semantic-adapter_test.ts")
    return result;
  const units = {
    physicalOwnerFixture: "41a421c765d72a5c35bcfc563ae27d1e2abd9f1dcbad53ff0fbae12595e16626",
    actualPhysicalFactory: "c0a4404adce42c06263c954f434b64834ab03e3d2ba088b6adae40975323011a",
  };
  const nodes = astNodes(module),
    fs = defaultImportBinding(module, "node:fs"),
    paths = defaultImportBinding(module, "node:path");
  if (
    !fs ||
    !paths ||
    !unchangedParameter(module, fs.key) ||
    !unchangedParameter(module, paths.key)
  )
    return result;
  const selected = reviewedFixtureVariables(nodes, units);
  if (!selected) return result;
  if (
    selected
      .flatMap(astNodes)
      .some(
        (node) =>
          node.type === "Identifier" &&
          ((node.value === "fs" && identifierKey(node) !== fs.key) ||
            (node.value === "path" && identifierKey(node) !== paths.key)),
      )
  )
    return result;
  const catalog = context.read("scripts/runtime-bundles/runtime-unused-entrypoint-owner.ts");
  const catalogModule = catalog ? parseSync(catalog, { syntax: "typescript" }) : undefined;
  const declarations = astNodes(catalogModule).filter(
    (node) =>
      node.type === "VariableDeclarator" &&
      ["base", "entrypointOwnerPaths"].includes(String(object(node.id)?.value)),
  );
  const entrypoint = importKey(module, "./runtime-unused-entrypoint-owner", "entrypointOwnerPaths");
  if (
    entrypoint &&
    declarations.length === 2 &&
    canonicalNativeUnitAstDigest(declarations) ===
      "ea538f6fbbd72c277c6eae304096fbb524f6516fc8fa6744b4d164b0fcfeeb3c" &&
    unchangedParameter(module, entrypoint)
  ) {
    const calls = astNodes(selected[1]).filter(
      (node) => node.type === "CallExpression" && object(node.callee)?.type === "Import",
    );
    if (calls.length === 1 && calls[0])
      result.set(calls[0], [
        "crates/katana-render-runtime/src/markdown/diagram_runtime/source/mermaid/runtime_definition.ts",
      ]);
  }
  // この二つはSDK偽装を拒否する実JS反例であり、生成内容にも追加のimport/実行を許可しない。
  const loops = nodes.filter(
    (node) =>
      node.type === "ForOfStatement" &&
      canonicalNativeUnitAstDigest(node) ===
        "852e87695c6a51a99b3699644912258fe958636c800edabd56b0f1037bdcb282",
  );
  if (loops.length === 1) {
    const calls = astNodes(loops[0]).filter(
      (node) => node.type === "CallExpression" && object(node.callee)?.type === "Import",
    );
    if (calls.length === 1 && calls[0]) result.set(calls[0], []);
  }
  return result;
}

const DUPLICATION_CLI_FIXTURE = {
  caller: "scripts/quality/duplication-check_test.ts",
  sources: [
    "scripts/quality/duplication-check.ts",
    "scripts/quality/duplication-schema.ts",
    "scripts/quality/owned-source-inventory.ts",
    "scripts/drawio/resource-common.ts",
    "scripts/drawio/resource-image-validation.ts",
  ],
  moduleAstSha256: "197b0836c5dd319b448c01c05b64dabc8474dd97c197f5716f8ef8705692e853",
};

// 一時repoで現sourceをhash照合してからCLIを起動するtest fixtureだけを実sourceへ結ぶ。

export { DUPLICATION_CLI_FIXTURE, semanticFixtureImports };
