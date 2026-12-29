import { parseSync } from "@swc/core";
import { astNodes, identifierKey } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import { canonicalNativeUnitAstDigest } from "./harness-graph-programs";
import { callArguments, functionNamed, importKey, memberOf } from "./harness-graph-syntax";
import { literal, object } from "./harness-graph-values";

function standardRawBiomeArrayVerified(
  fn: Record<string, unknown>,
  selected: { call: Record<string, unknown>; array: Record<string, unknown> },
  key: string | undefined,
  context: SourceCodeContext,
): boolean {
  const elements = Array.isArray(selected.array.elements) ? selected.array.elements : [];
  const output = object(object(elements[4])?.expression);
  const parts = Array.isArray(output?.quasis) ? output.quasis : [];
  const expressions = Array.isArray(output?.expressions) ? output.expressions : [];
  const command = ["bun", "run", "biome", "--reporter=json"];
  const snapshot = context.read("package.json");
  if (
    elements.length !== 6 ||
    elements.some((element) => object(element)?.spread) ||
    command.some((value, index) => literal(object(elements[index])?.expression) !== value) ||
    output?.type !== "TemplateLiteral" ||
    parts.length !== 2 ||
    object(parts[0])?.cooked !== "--reporter-file=" ||
    object(parts[1])?.cooked !== "" ||
    expressions.length !== 1 ||
    object(expressions[0])?.type !== "Identifier" ||
    literal(object(elements[5])?.expression) !== "--max-diagnostics=none" ||
    !snapshot ||
    object(object(JSON.parse(snapshot))?.scripts)?.biome !== "biome check --error-on-warnings"
  )
    return false;
  // 同arrayの既知4参照だけを許可し、追加alias・push・別consumerへの流出を拒否する。
  const nodes = astNodes(fn);
  const references = nodes.filter((node) => identifierKey(node) === key);
  const freeze = nodes.find(
    (node) =>
      node.type === "CallExpression" &&
      memberOf(node.callee, "Object:1", "freeze") &&
      identifierKey(
        object(Array.isArray(node.arguments) ? node.arguments[0] : undefined)?.expression,
      ) === key,
  );
  const freezeArgs = Array.isArray(freeze?.arguments)
    ? freeze.arguments.map((arg) => object(arg)?.expression)
    : [];
  const log = nodes.find(
    (node) => node.type === "CallExpression" && memberOf(node.callee, "JSON:1", "stringify"),
  );
  const logValue = object(
    object(Array.isArray(log?.arguments) ? log.arguments[0] : undefined)?.expression,
  );
  const properties = Array.isArray(logValue?.properties) ? logValue.properties : [];
  return (
    references.length === 4 &&
    freezeArgs?.length === 1 &&
    identifierKey(freezeArgs[0]) === key &&
    properties.filter((node) => identifierKey(node) === key).length === 1 &&
    nodes.every(
      (node) =>
        node.type !== "CallExpression" ||
        !astNodes(node.callee).some((target) => identifierKey(target) === key),
    )
  );
}

// 公式launcherのruntime照会だけを登録し、任意のNode評価を許可しない。
function standardBiomeToolCommands(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): Set<Record<string, unknown>> {
  const result = new Set<Record<string, unknown>>();
  if (context?.name !== "scripts/runtime-bundles/runtime-unused-check.ts") return result;
  const pin = functionNamed(module, "standardBiomeToolPin"),
    tools = functionNamed(module, "standardBiomeTools");
  if (
    !pin ||
    !tools ||
    canonicalNativeUnitAstDigest(pin) !==
      "d9d214d772554d23b0c51d9dae5ad038bd6536665d246acdf07525496cf72460" ||
    canonicalNativeUnitAstDigest(tools) !==
      "7d2985e670a841690d9bdc94255068882f1070783166ad2ee686f8b6c5c32e17"
  )
    return result;
  const nativePackage = functionNamed(module, "standardBiomeNativePackage");
  if (
    !nativePackage ||
    canonicalNativeUnitAstDigest(nativePackage) !==
      "566f38f1efe9f61b318ae126a2d7cb5eb346c0c50e9c81e152f7add10717e4a0"
  )
    return result;
  const exec = importKey(module, "node:child_process", "execFileSync");
  for (const call of [...astNodes(tools), ...astNodes(nativePackage)])
    if (callArguments(call, exec)) result.add(call);
  return result;
}

function gitInventoryConsumersVerified(
  module: Record<string, unknown>,
  context: SourceCodeContext,
): boolean {
  const local = functionNamed(module, "assertCurrentGitSourceSet");
  const nativeCalls = astNodes(module).filter((node) =>
    callArguments(node, identifierKey(local?.identifier)),
  );
  if (
    canonicalNativeUnitAstDigest(nativeCalls) !==
    "f6d7d84c736c6c7ccbfc2e4aa62fbb24b6853cb115684babb510a35925f3857a"
  )
    return false;
  const source = context.read("scripts/mermaid/native-cli-managed-inputs.ts");
  if (!source) return false;
  const managed = parseSync(source, { syntax: "typescript", tsx: true }) as unknown as Record<
    string,
    unknown
  >;
  const key = importKey(managed, "./native-build-receipt", "assertCurrentGitSourceSet");
  const managedCalls = astNodes(managed).filter((node) => callArguments(node, key));
  return (
    canonicalNativeUnitAstDigest(managedCalls) ===
    "8802f95529c87305942d1b71c4d18604a69cd00f435b5325557dea898902f3ab"
  );
}

// native receipt の現source集合確認に使う二つのGit読取tupleだけを登録する。
function gitSourceInventoryCalls(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): Set<Record<string, unknown>> {
  const result = new Set<Record<string, unknown>>();
  if (context?.name !== "scripts/mermaid/native-build-receipt.ts") return result;
  const inventory = functionNamed(module, "assertCurrentGitSourceSet");
  if (
    !inventory ||
    canonicalNativeUnitAstDigest(inventory, [], true) !==
      "6c498325892b2a74804f821349c5f2628c4df7bfcdbe95e63a24af6cc87040ba" ||
    !gitInventoryConsumersVerified(module, context)
  )
    return result;
  const exec = importKey(module, "node:child_process", "execFileSync");
  for (const node of astNodes(inventory)) if (callArguments(node, exec)) result.add(node);
  return result;
}

export { gitSourceInventoryCalls, standardBiomeToolCommands, standardRawBiomeArrayVerified };
