const object = (value: unknown): Record<string, unknown> | undefined =>
  value !== null && typeof value === "object" && !Array.isArray(value)
    ? (value as Record<string, unknown>)
    : undefined;
const literal = (value: unknown): string | undefined => {
  const node = object(value);
  return node?.type === "StringLiteral" && typeof node.value === "string" ? node.value : undefined;
};

function identifierKey(value: unknown): string | undefined {
  const node = object(value);
  return node?.type === "Identifier" ? `${node.value}:${node.ctxt}` : undefined;
}

function nodePathBindings(module: Record<string, unknown>): Set<string> {
  const body = Array.isArray(module.body) ? module.body : [];
  return new Set(
    body.flatMap((value) => {
      const node = object(value);
      if (
        node?.type !== "ImportDeclaration" ||
        node.typeOnly ||
        literal(node.source) !== "node:path"
      )
        return [];
      const specifiers = Array.isArray(node.specifiers) ? node.specifiers : [];
      return specifiers.flatMap((value) => {
        const specifier = object(value);
        if (
          !["ImportDefaultSpecifier", "ImportNamespaceSpecifier"].includes(String(specifier?.type))
        )
          return [];
        return identifierKey(specifier?.local) ?? [];
      });
    }),
  );
}

function visitAstChildren(
  node: Record<string, unknown>,
  visit: (
    value: unknown,
    parent?: Record<string, unknown>,
    grandparent?: Record<string, unknown>,
  ) => void,
  parent?: Record<string, unknown>,
  grandparent?: Record<string, unknown>,
): void {
  for (const key in node) {
    if (!Object.hasOwn(node, key)) continue;
    const child = node[key];
    if (child !== null && typeof child === "object") visit(child, parent, grandparent);
  }
}

const moduleAstNodes = new WeakMap<object, readonly Record<string, unknown>[]>();

function astNodes(value: unknown): readonly Record<string, unknown>[] {
  const root = object(value);
  // WHY: 同じ構文木をローカルとCIの経路検査で参照する間だけ、全ノードの走査結果を再利用する。
  const module = root?.type === "Module" || root?.type === "Script" ? root : undefined;
  const cached = module && moduleAstNodes.get(module);
  if (cached) return cached;
  const nodes: Record<string, unknown>[] = [];
  const visit = (value: unknown): void => {
    if (Array.isArray(value)) {
      for (const child of value) visit(child);
      return;
    }
    const node = object(value);
    if (!node) return;
    nodes.push(node);
    visitAstChildren(node, visit);
  };
  visit(value);
  if (module) moduleAstNodes.set(module, nodes);
  return nodes;
}

export { astNodes, identifierKey, literal, nodePathBindings, object, visitAstChildren };
