import { identifierKey } from "./harness-graph-ast";
import { literal, object } from "./harness-graph-values";

type ProcessBinding = { method: string; api: "node" | "bun" };

const processMethods = ["spawn", "spawnSync", "execFile", "execFileSync", "exec", "execSync"];
const nodeProcessModules = ["node:child_process", "child_process"];

function processBindings(module: Record<string, unknown>): Map<string, ProcessBinding> {
  const body = Array.isArray(module.body) ? module.body : [];
  return new Map(
    body.flatMap((value): [string, ProcessBinding][] => {
      const node = object(value);
      if (
        node?.type !== "ImportDeclaration" ||
        node.typeOnly ||
        !["node:child_process", "child_process", "bun"].includes(literal(node.source) ?? "")
      )
        return [];
      const specifiers = Array.isArray(node.specifiers) ? node.specifiers : [];
      return specifiers.flatMap((value): [string, ProcessBinding][] => {
        const specifier = object(value);
        const key = identifierKey(specifier?.local);
        if (!key || specifier?.isTypeOnly) return [];
        const method =
          specifier?.type === "ImportSpecifier"
            ? String(object(specifier.imported)?.value ?? object(specifier.local)?.value)
            : "*";
        return [[key, { method, api: literal(node.source) === "bun" ? "bun" : "node" }]];
      });
    }),
  );
}

function processMethod(
  callee: Record<string, unknown> | undefined,
  bindings: Map<string, ProcessBinding>,
): ProcessBinding | undefined {
  if (callee?.type === "Identifier") return bindings.get(identifierKey(callee) ?? "");
  if (callee?.type !== "MemberExpression") return undefined;
  const key = identifierKey(callee.object);
  const binding = bindings.get(key ?? "");
  if (key !== "Bun:1" && binding?.method !== "*") return undefined;
  return object(callee.property)?.type === "Identifier"
    ? {
        method: String(object(callee.property)?.value),
        api: key === "Bun:1" ? "bun" : (binding?.api ?? "node"),
      }
    : undefined;
}

export { nodeProcessModules, type ProcessBinding, processBindings, processMethod, processMethods };
