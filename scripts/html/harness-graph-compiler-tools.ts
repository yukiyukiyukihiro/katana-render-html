import { astNodes, identifierKey, nodePathBindings } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import { standardRawBiomeArrayVerified } from "./harness-graph-biome";
import { processMethod } from "./harness-graph-process-bindings";
import { canonicalNativeUnitAstDigest } from "./harness-graph-programs";
import { importDirectoryJoin } from "./harness-graph-proxy";
import {
  callArguments,
  functionNamed,
  functionStatements,
  importKey,
  memberOf,
  unchangedParameter,
} from "./harness-graph-syntax";
import { literal, object } from "./harness-graph-values";

const TYPESCRIPT_QUERY_AST_SHA256 =
  "0fb2f339aa00f0fae799338ee89cc04427059174fddc4fd57cbae2017199cbdb";

function typeScriptQueryCall(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): Record<string, unknown> | undefined {
  if (context?.name !== "scripts/quality/owned-type-projects.ts") return undefined;
  const names = ["safeRelative", "safeFile", "queryTypeProject", "compilerRuntime"];
  const functions = names.map((name) => functionNamed(module, name));
  if (functions.some((fn) => !fn)) return undefined;
  const moduleNodes = astNodes(module);
  if (
    functions.some(
      (fn) =>
        moduleNodes.filter(
          (node) =>
            node.type === "FunctionDeclaration" &&
            identifierKey(node.identifier) === identifierKey(fn?.identifier),
        ).length !== 1,
    )
  )
    return undefined;
  if (canonicalNativeUnitAstDigest(functions) !== TYPESCRIPT_QUERY_AST_SHA256) return undefined;
  const launch = importKey(module, "node:child_process", "execFileSync");
  const paths = nodePathBindings(module);
  const keys = [launch, ...paths, ...functions.map((fn) => identifierKey(fn?.identifier))];
  if (keys.some((key) => !unchangedParameter(module, key))) return undefined;
  const calls = astNodes(functions[2]).filter(
    (node) => node.type === "CallExpression" && identifierKey(node.callee) === launch,
  );
  const call = calls.length === 1 ? calls[0] : undefined;
  const args = callArguments(call, launch);
  const argv = object(args?.[1]);
  const elements = Array.isArray(argv?.elements) ? argv.elements : [];
  return args?.length === 3 &&
    memberOf(args[0], "process:1", "execPath") &&
    argv?.type === "ArrayExpression" &&
    elements.length === 4 &&
    !elements.some((element) => object(element)?.spread) &&
    importDirectoryJoin(object(elements[0])?.expression, paths) ===
      "../../node_modules/typescript/bin/tsc" &&
    literal(object(elements[1])?.expression) === "--showConfig" &&
    literal(object(elements[2])?.expression) === "--project"
    ? call
    : undefined;
}

// 同じ実arrayをspawnとrawログへ渡す既存関数に限定し、汎用const-array推論はしない。
const BIOME_CONTEXT_AST_SHA256 = "b99a3c031a8da67cf61e11d2248401446f7fda9309e62fb3720ace692d9f7002";

function biomeContextCommand(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
  functionName: "contextDiagnostics" | "collectStandardUnusedRawBiome" = "contextDiagnostics",
): { call: Record<string, unknown>; array: Record<string, unknown> } | undefined {
  if (context?.name !== "scripts/runtime-bundles/runtime-unused-check.ts") return undefined;
  const fn = functionNamed(module, functionName);
  if (
    !fn ||
    (functionName === "contextDiagnostics" &&
      canonicalNativeUnitAstDigest(fn) !== BIOME_CONTEXT_AST_SHA256)
  )
    return undefined;
  if (
    astNodes(module).filter(
      (node) =>
        node.type === "FunctionDeclaration" &&
        identifierKey(node.identifier) === identifierKey(fn.identifier),
    ).length !== 1
  )
    return undefined;
  const nodes = astNodes(fn);
  const calls = nodes.filter(
    (node) => processMethod(object(node.callee), new Map())?.method === "spawnSync",
  );
  const call = calls.length === 1 ? calls[0] : undefined;
  const args = Array.isArray(call?.arguments) ? call.arguments : [];
  const key = identifierKey(object(args[0])?.expression);
  const statements = functionStatements(fn);
  const declarations = statements
    .filter((node) => node.type === "VariableDeclaration" && node.kind === "const")
    .flatMap((node) => (Array.isArray(node.declarations) ? node.declarations : []))
    .map(object)
    .filter((node) => identifierKey(node?.id) === key);
  const array = object(declarations[0]?.init);
  const selected =
    call &&
    key &&
    declarations.length === 1 &&
    array?.type === "ArrayExpression" &&
    unchangedParameter(fn, key) &&
    args.length === 2 &&
    !args.some((arg) => object(arg)?.spread)
      ? { call, array }
      : undefined;
  return selected &&
    (functionName === "contextDiagnostics" ||
      standardRawBiomeArrayVerified(fn, selected, key, context))
    ? selected
    : undefined;
}

export { biomeContextCommand, typeScriptQueryCall };
