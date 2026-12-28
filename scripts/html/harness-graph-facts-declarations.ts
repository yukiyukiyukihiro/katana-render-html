import { identifierKey } from "./harness-graph-ast";
import { canonicalNativeUnitAstDigest } from "./harness-graph-programs";
import { callArguments, functionNamed, importKey } from "./harness-graph-syntax";
import { literal, object } from "./harness-graph-values";

const CLASSIC_FACTS_AST = {
  manifestSchema: "4f3bc09febd0fa4ab07cc9d44be39c800247f103ba466ba29b1c606addcbab19",
  rangeSchema: "1669679b1b5636b2cb4afab69338d466a48184e6562763c207d76768160e4c4b",
  RUST_CLASSIC_INPUT_PATHS: "e1ff2062016a527a4c043cccb4a4400e6652fab81f88e5a3529dd896b215c1d0",
  factPaths: "9159a6ee11e1cb39f40082b3428a97b07a2f34b2678e8dd377a68571eb58c348",
  scriptEntry: "60b243937e96cddd057ad490114fb07bab5823963c86310fc11641821d5199f6",
  relativeIdentity: "51533ef50bf54562579d7cec2781eb1c865e62198d14dbed835675d9af901974",
  reportSchema: "2cfa74c047e93cd9cfafa1b9eaef4753e6bf71a88c39b7cfc84e5c95e118de7c",
  physicalInputs: "3b0dcedcca61b01578f9248e5a98d1b226450761e74420e71daeb0af46d5d97c",
  validateRange: "bbcb60566a7321003ebcdba19185b038a5a0900fba8b45a19e17c75292d68377",
  validateOutput: "4db5e1eb75453021da952a2da27e3a9cd5ad9cc0baa71434b424e2ae72cfe6f0",
  inspectRustClassicScriptFacts: "effab2aca90d69ebdc300603e05fc8dd888d8b92b007c33cd2d4c215cf7d9d02",
} as const;

function factsDeclarationsVerified(
  module: Record<string, unknown>,
  expectedNodes: Readonly<Record<string, string>>,
): boolean {
  const body = Array.isArray(module.body) ? module.body.map(object) : [];
  const declarations = body.map((node) =>
    node?.type === "ExportDeclaration" ? object(node.declaration) : node,
  );
  for (const [name, expected] of Object.entries(expectedNodes)) {
    const nodes = declarations.filter((node) =>
      node?.type === "FunctionDeclaration"
        ? object(node.identifier)?.value === name
        : node?.type === "VariableDeclaration" &&
          Array.isArray(node.declarations) &&
          node.declarations.length === 1 &&
          object(object(node.declarations[0])?.id)?.value === name,
    );
    if (nodes.length !== 1 || canonicalNativeUnitAstDigest(nodes[0], [], true) !== expected)
      return false;
  }
  return true;
}

function classicSchemaEntriesVerified(
  module: Record<string, unknown>,
  variables: readonly (Record<string, unknown> | undefined)[],
): boolean {
  const entryCalls = [
    ["runtimeEntry", "mermaid-runtime.min.js", "MERMAID_RUNTIME"],
    ["vendorEntry", "mermaid.min.js", "bundle"],
    ["pluginEntry", "mermaid-zenuml.min.js", "zenuml_bundle"],
    ["zenumlEntry", "zenuml-runtime.min.js", "ZENUML_RUNTIME"],
    ["renderEntry", "render-mermaid.js", "request_json"],
  ];
  const entryFunction = functionNamed(module, "scriptEntry");
  for (const [name, file, binding] of entryCalls) {
    const declaration = variables.find(
      (node) =>
        Array.isArray(node?.declarations) &&
        object(object(node.declarations[0])?.id)?.value === name,
    );
    const list = Array.isArray(declaration?.declarations) ? declaration.declarations : [];
    const args = callArguments(object(list[0])?.init, identifierKey(entryFunction?.identifier));
    if (
      !args ||
      args.length !== (name === "renderEntry" ? 3 : 2) ||
      literal(args[0]) !== file ||
      literal(args[1]) !== binding ||
      (name === "renderEntry" && object(args[2])?.value !== true)
    )
      return false;
  }
  return (
    !!importKey(module, "zod", "z") &&
    !!importKey(module, "./runtime-unused-origin", "physicalUnusedSource") &&
    !!importKey(module, "./runtime-unused-source-map", "Lines")
  );
}

function classicFactsShapesVerified(module: Record<string, unknown>): boolean {
  const body = Array.isArray(module.body) ? module.body.map(object) : [];
  const declarations = body.map((node) =>
    node?.type === "ExportDeclaration" ? object(node.declaration) : node,
  );
  if (!factsDeclarationsVerified(module, CLASSIC_FACTS_AST)) return false;
  const variableNames = [
    "RUST_CLASSIC_INPUT_PATHS",
    "factPaths",
    "rangeSchema",
    "runtimeEntry",
    "vendorEntry",
    "pluginEntry",
    "zenumlEntry",
    "renderEntry",
    "manifestSchema",
    "reportSchema",
  ];
  const variables = declarations.filter((node) => node?.type === "VariableDeclaration");
  if (
    variables.length !== variableNames.length ||
    variables.some(
      (node) =>
        !Array.isArray(node?.declarations) ||
        node.declarations.length !== 1 ||
        !variableNames.includes(String(object(object(node.declarations[0])?.id)?.value)),
    )
  )
    return false;
  if (!classicSchemaEntriesVerified(module, variables)) return false;
  const effects = declarations.filter(
    (node) =>
      node &&
      ![
        "ImportDeclaration",
        "FunctionDeclaration",
        "VariableDeclaration",
        "TsTypeAliasDeclaration",
      ].includes(String(node.type)),
  );
  return effects.length === 0;
}

export { classicFactsShapesVerified, factsDeclarationsVerified };
