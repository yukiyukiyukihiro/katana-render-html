import { identifierKey } from "./harness-graph-ast";
import { childCode, execFileCode } from "./harness-graph-interpreter";
import {
  nodeProcessModules,
  type ProcessBinding,
  processMethod,
  processMethods,
} from "./harness-graph-process-bindings";
import { callArguments, memberOf } from "./harness-graph-syntax";
import type { DomainProcessRoute } from "./harness-graph-traversal";
import { literal, object, type ResolvedStaticBindings } from "./harness-graph-values";

function domainProcessCode(
  node: Record<string, unknown>,
  domain: DomainProcessRoute,
): string[] | undefined {
  const args = Array.isArray(node.arguments) ? node.arguments : [];
  if (args.some((arg) => object(arg)?.spread)) return undefined;
  if (node === domain.chromeFontIdentityProbeCall) return [];
  const binary = domain.nativeBinary ?? domain.unitBinary;
  if (binary && identifierKey(object(args[0])?.expression) === binary) return [];
  if (!memberOf(object(args[0])?.expression, domain.observerRequest, "observerPython"))
    return undefined;
  const array = object(object(args[1])?.expression);
  const elements = Array.isArray(array?.elements) ? array.elements : [];
  return array?.type === "ArrayExpression" &&
    !object(elements[0])?.spread &&
    callArguments(object(elements[0])?.expression, domain.collector)?.length === 0
    ? ["!execute-local:browser-process-observe.py"]
    : undefined;
}

function importedCallCode(
  callee: Record<string, unknown> | undefined,
  first: unknown,
): string[] | undefined {
  if (!(callee?.type === "Import" || (callee?.type === "Identifier" && callee.value === "require")))
    return undefined;
  const name = literal(first);
  return nodeProcessModules.includes(name ?? "")
    ? [name ?? "!unresolved-import", "!unresolved-executable"]
    : [name ?? "!unresolved-import"];
}

function callCode(
  node: Record<string, unknown>,
  bindings: Set<string>,
  staticBindings: () => ResolvedStaticBindings,
  processes: Map<string, ProcessBinding>,
  domain: DomainProcessRoute,
): string[] {
  if (
    node === domain.nativeWidthCall ||
    node === domain.nativeWidthConsumerCall ||
    node === domain.classicFactsCall ||
    node === domain.mathjaxFactsCall ||
    node === domain.unitProgramCall ||
    node === domain.nativeFrameCall ||
    node === domain.chromeFontIdentityProbeCall
  )
    return [];
  const callee = object(node.callee);
  const args = Array.isArray(node.arguments) ? node.arguments : [];
  const first = object(args[0])?.expression;
  const imported = importedCallCode(callee, first);
  if (imported) return imported;
  const binding = processMethod(callee, processes);
  const method = binding?.method;
  if (!processMethods.includes(String(method)))
    return binding?.api === "node" ? ["!unresolved-executable"] : [];
  if (args.some((arg) => object(arg)?.spread)) return ["!unresolved-executable"];
  if (
    binding?.api === "node" &&
    ["spawn", "spawnSync", "execFile", "execFileSync"].includes(String(method))
  ) {
    const resolved = domainProcessCode(node, domain);
    if (resolved !== undefined) return resolved;
    return execFileCode(args, bindings, staticBindings());
  }
  return childCode(first, bindings, staticBindings());
}

function directCallOf(
  node: Record<string, unknown>,
  parent: Record<string, unknown> | undefined,
): boolean {
  return parent?.type === "CallExpression" && parent.callee === node;
}

function nodeProcessEscaped(
  node: Record<string, unknown>,
  parent: Record<string, unknown> | undefined,
  grandparent: Record<string, unknown> | undefined,
  binding: ProcessBinding,
  processes: Map<string, ProcessBinding>,
): boolean {
  // importの束縛を別名・引数・computed accessへ渡す経路は静的な直接呼出しではない。
  if (binding.method !== "*")
    return !(directCallOf(node, parent) && processMethods.includes(binding.method));
  return !(
    parent?.type === "MemberExpression" &&
    parent.object === node &&
    directCallOf(parent, grandparent) &&
    processMethods.includes(processMethod(parent, processes)?.method ?? "")
  );
}

function isTypeofReference(
  node: Record<string, unknown>,
  parent: Record<string, unknown> | undefined,
): boolean {
  return (
    parent?.type === "UnaryExpression" && parent.operator === "typeof" && parent.argument === node
  );
}

function bunNamespaceEscaped(
  node: Record<string, unknown>,
  parent: Record<string, unknown> | undefined,
  processes: Map<string, ProcessBinding>,
): boolean {
  const key = identifierKey(node);
  const binding = processes.get(key ?? "");
  if (key !== "Bun:1" && !(binding?.api === "bun" && binding.method === "*")) return false;
  if (isTypeofReference(node, parent)) return false;
  // named member は既存の process method 検査へ渡し、namespace 全体の別名化は拒否する。
  return !(
    parent?.type === "MemberExpression" &&
    parent.object === node &&
    object(parent.property)?.type === "Identifier"
  );
}

export { bunNamespaceEscaped, callCode, directCallOf, isTypeofReference, nodeProcessEscaped };
