import { identifierKey, literal, object } from "./harness-graph-ast";
import { memberOf } from "./harness-graph-syntax";

function defaultImportBinding(
  module: Record<string, unknown>,
  source: string,
): { key: string; local: Record<string, unknown> } | undefined {
  const imports = (Array.isArray(module.body) ? module.body : [])
    .map(object)
    .filter(
      (node) =>
        node?.type === "ImportDeclaration" && !node.typeOnly && literal(node.source) === source,
    );
  if (imports.length !== 1) return undefined;
  const specifiers = Array.isArray(imports[0]?.specifiers) ? imports[0]?.specifiers : [];
  const defaults = specifiers.map(object).filter((node) => node?.type === "ImportDefaultSpecifier");
  const local = object(defaults[0]?.local);
  const key = identifierKey(local);
  return defaults.length === 1 && local && key ? { key, local } : undefined;
}

function memberCallArguments(
  value: unknown,
  objectKey: string | undefined,
  property: string,
): unknown[] | undefined {
  const node = object(value);
  const args = Array.isArray(node?.arguments) ? node.arguments : [];
  if (
    node?.type !== "CallExpression" ||
    object(node.callee)?.computed === true ||
    !memberOf(node.callee, objectKey, property) ||
    args.some((arg) => object(arg)?.spread)
  )
    return undefined;
  return args.map((arg) => object(arg)?.expression);
}

function importMetaDirectory(value: unknown): boolean {
  const node = object(value);
  const meta = object(node?.object);
  return (
    node?.type === "MemberExpression" &&
    meta?.type === "MetaProperty" &&
    meta.kind === "import.meta" &&
    object(node.property)?.type === "Identifier" &&
    object(node.property)?.value === "dir"
  );
}

export { defaultImportBinding, importMetaDirectory, memberCallArguments };
