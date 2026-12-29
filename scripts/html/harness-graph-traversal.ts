import { object, visitAstChildren } from "./harness-graph-ast";
import { declarationCode } from "./harness-graph-host-evidence";

interface DomainProcessRoute {
  nativeBinary?: string;
  unitBinary?: string;
  unitProgramCall?: Record<string, unknown>;
  chromeFontIdentityProbeCall?: Record<string, unknown>;
  observerRequest?: string;
  collector?: string;
  nativeWidthCall?: Record<string, unknown>;
  nativeWidthConsumerCall?: Record<string, unknown>;
  classicFactsCall?: Record<string, unknown>;
  mathjaxFactsCall?: Record<string, unknown>;
  nativeFrameCall?: Record<string, unknown>;
}

interface SourceSyntaxNode {
  node: Record<string, unknown>;
  parent: Record<string, unknown> | undefined;
  grandparent: Record<string, unknown> | undefined;
}

const sourceSyntaxNodes = new WeakMap<object, readonly SourceSyntaxNode[]>();
const sourceSyntaxTypes = new Set([
  "ImportDeclaration",
  "TsImportEqualsDeclaration",
  "ExportAllDeclaration",
  "ExportNamedDeclaration",
  "CallExpression",
  "Identifier",
  "MemberExpression",
]);

function sourceSyntax(module: Record<string, unknown>): readonly SourceSyntaxNode[] {
  const cached = sourceSyntaxNodes.get(module);
  if (cached) return cached;
  const nodes: SourceSyntaxNode[] = [];
  const visit = (
    value: unknown,
    parent?: Record<string, unknown>,
    grandparent?: Record<string, unknown>,
  ): void => {
    if (Array.isArray(value)) {
      for (const child of value) visit(child, parent, grandparent);
      return;
    }
    const node = object(value);
    if (!node) return;
    const type = node.type;
    if (typeof type === "string" && sourceSyntaxTypes.has(type))
      nodes.push({ node, parent, grandparent });
    if (type !== "ImportDeclaration" && type !== "TsTypeQuery")
      visitAstChildren(node, visit, node, parent);
  };
  visit(module);
  sourceSyntaxNodes.set(module, nodes);
  return nodes;
}

function appendSyntaxReferences(
  result: string[],
  module: Record<string, unknown>,
  referencesForCall: (node: Record<string, unknown>) => string[],
  escaped: (syntax: SourceSyntaxNode) => boolean,
): void {
  // WHY: 呼出元ごとの判定は維持し、同じモジュールの構文と親子関係だけを再利用する。
  for (const syntax of sourceSyntax(module)) {
    const { node } = syntax;
    if (node.type === "CallExpression") result.push(...referencesForCall(node));
    else if (node.type === "Identifier" || node.type === "MemberExpression") {
      if (escaped(syntax)) result.push("!unresolved-executable");
    } else result.push(...declarationCode(node));
  }
}

export { appendSyntaxReferences, type DomainProcessRoute };
