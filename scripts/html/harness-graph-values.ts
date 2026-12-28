import { astNodes, identifierKey, literal, object } from "./harness-graph-ast";
export const isCode = (name: string): boolean => /\.(?:[cm]?[jt]sx?|py|sh|rs)$/.test(name);
function staticString(value: unknown, bindings: Map<string, string>): string | undefined {
  const node = object(value);
  if (node?.type === "StringLiteral")
    return typeof node.value === "string" ? node.value : undefined;
  if (node?.type === "TemplateLiteral") {
    const expressions = Array.isArray(node.expressions) ? node.expressions : [];
    const quasis = Array.isArray(node.quasis) ? node.quasis : [];
    const cooked = object(quasis[0])?.cooked;
    return expressions.length === 0 && quasis.length === 1 && typeof cooked === "string"
      ? cooked
      : undefined;
  }
  return node?.type === "Identifier" ? bindings.get(identifierKey(node) ?? "") : undefined;
}

function assignmentTarget(node: Record<string, unknown>): unknown {
  if (node.type === "AssignmentExpression") return node.left;
  if (node.type === "UpdateExpression") return node.argument;
  return node.type === "ForInStatement" || node.type === "ForOfStatement" ? node.left : undefined;
}

function assignedBindings(module: Record<string, unknown>): Set<string> {
  return new Set(
    astNodes(module).flatMap((node) =>
      astNodes(assignmentTarget(node)).flatMap((target) => {
        const key = identifierKey(target);
        return key ? [key] : [];
      }),
    ),
  );
}

interface StaticStringCandidate {
  key: string;
  kind: string;
  value?: string;
  importPath?: string;
  block?: object;
  end?: number;
}

interface StaticStringBinding {
  value?: string;
  importPath?: string;
  block: object;
  end: number;
}

interface ResolvedStaticBindings {
  strings: Map<string, string>;
  importPaths: Map<string, string>;
}

export {
  assignedBindings,
  literal,
  object,
  type ResolvedStaticBindings,
  type StaticStringBinding,
  type StaticStringCandidate,
  staticString,
};
