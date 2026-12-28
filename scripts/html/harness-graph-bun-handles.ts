import { astNodes, identifierKey } from "./harness-graph-ast";
import {
  bunNamespaceEscaped,
  directCallOf,
  isTypeofReference,
  nodeProcessEscaped,
} from "./harness-graph-calls";
import {
  type ProcessBinding,
  processMethod,
  processMethods,
} from "./harness-graph-process-bindings";
import { callArguments, importKey, memberOf } from "./harness-graph-syntax";
import { assignedBindings, literal, object } from "./harness-graph-values";

function globalBunReference(node: Record<string, unknown>): boolean {
  if (node.type !== "MemberExpression" || identifierKey(node.object) !== "globalThis:1")
    return false;
  const property = object(node.property);
  return property?.type === "Identifier"
    ? property.value === "Bun"
    : property?.type === "Computed" && literal(property.expression) === "Bun";
}

function bunSpyArgument(
  value: unknown,
  spyOn: string,
  assigned: Set<string>,
): { key: string; target: object } | undefined {
  const variable = object(value);
  const key = identifierKey(variable?.id);
  const initializer = object(variable?.init);
  const implementation = object(initializer?.callee);
  const call = object(implementation?.object);
  const args = callArguments(call, spyOn);
  const mockArgs = Array.isArray(initializer?.arguments) ? initializer.arguments : [];
  if (
    !key ||
    assigned.has(key) ||
    initializer?.type !== "CallExpression" ||
    implementation?.type !== "MemberExpression" ||
    object(implementation.property)?.type !== "Identifier" ||
    object(implementation.property)?.value !== "mockImplementation" ||
    mockArgs.length !== 1 ||
    object(mockArgs[0])?.spread ||
    args?.length !== 2 ||
    identifierKey(args[0]) !== "Bun:1" ||
    literal(args[1]) !== "spawn"
  )
    return undefined;
  const target = object(args[0]);
  return target ? { key, target } : undefined;
}

function reviewedBunSpyArguments(module: Record<string, unknown>): Set<object> {
  const spyOn = importKey(module, "bun:test", "spyOn");
  const allowed = new Set<object>();
  if (!spyOn) return allowed;
  const assigned = assignedBindings(module);
  if (assigned.has(spyOn) || assigned.has("Bun:1")) return allowed;
  const nodes = astNodes(module);
  const restores = new Set(
    nodes
      .filter(
        (node) =>
          node.type === "CallExpression" &&
          memberOf(node.callee, identifierKey(object(node.callee)?.object), "mockRestore") &&
          Array.isArray(node.arguments) &&
          node.arguments.length === 0,
      )
      .map((node) => object(object(node.callee)?.object)),
  );
  const declarations = nodes
    .filter((node) => node.type === "VariableDeclaration" && node.kind === "const")
    .flatMap((node) => (Array.isArray(node.declarations) ? node.declarations : []));
  for (const value of declarations) {
    const variable = object(value);
    const candidate = bunSpyArgument(variable, spyOn, assigned);
    if (!candidate) continue;
    const uses = nodes.filter((node) => identifierKey(node) === candidate.key);
    if (uses.length === 2 && uses.every((node) => node === variable?.id || restores.has(node)))
      allowed.add(candidate.target);
  }
  return allowed;
}

function processApiEscaped(
  node: Record<string, unknown>,
  parent: Record<string, unknown> | undefined,
  grandparent: Record<string, unknown> | undefined,
  processes: Map<string, ProcessBinding>,
): boolean {
  if (bunNamespaceEscaped(node, parent, processes)) return true;
  if (globalBunReference(node)) return !isTypeofReference(node, parent);
  const binding = processes.get(identifierKey(node) ?? "");
  if (binding && (binding.api === "node" || processMethods.includes(binding.method)))
    return nodeProcessEscaped(node, parent, grandparent, binding, processes);
  return bunMemberEscaped(node, parent, processes);
}

function bunMemberEscaped(
  node: Record<string, unknown>,
  parent: Record<string, unknown> | undefined,
  processes: Map<string, ProcessBinding>,
): boolean {
  if (node.type !== "MemberExpression") return false;
  const method = processMethod(node, processes);
  const key = identifierKey(node.object);
  const namespace = processes.get(key ?? "");
  const computed = object(node.property)?.type === "Computed";
  const bunNamespace = key === "Bun:1" || (namespace?.api === "bun" && namespace.method === "*");
  if (method?.api !== "bun" && !(computed && bunNamespace)) return false;
  return (
    (computed || processMethods.includes(method?.method ?? "")) &&
    !(directCallOf(node, parent) && !computed)
  );
}

export { processApiEscaped, reviewedBunSpyArguments };
