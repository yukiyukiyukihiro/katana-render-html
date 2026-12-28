import { astNodes, identifierKey } from "./harness-graph-ast";
import { type defaultImportBinding, memberCallArguments } from "./harness-graph-import-bindings";
import { functionNamed, functionStatements } from "./harness-graph-syntax";
import { object } from "./harness-graph-values";

function namedCallInitializer(
  fn: Record<string, unknown>,
  name: string,
  objectKey: string | undefined,
  property: string,
):
  | {
      args: unknown[];
      binding: string;
      call: Record<string, unknown>;
      identifier: Record<string, unknown>;
      index: number;
      memberObject: Record<string, unknown>;
    }
  | undefined {
  const statements = functionStatements(fn);
  const matches = statements.flatMap((statement, index) => {
    if (statement.type !== "VariableDeclaration" || statement.kind !== "const") return [];
    const declarations = Array.isArray(statement.declarations) ? statement.declarations : [];
    return declarations.flatMap((value) => {
      const declaration = object(value);
      const args = memberCallArguments(declaration?.init, objectKey, property);
      const binding = identifierKey(declaration?.id);
      const call = object(declaration?.init);
      const identifier = object(declaration?.id);
      const memberObject = object(object(call?.callee)?.object);
      return object(declaration?.id)?.value === name &&
        args &&
        binding &&
        call &&
        identifier &&
        memberObject
        ? [{ args, binding, call, identifier, index, memberObject }]
        : [];
    });
  });
  return matches.length === 1 ? matches[0] : undefined;
}

function bunSpawnSyncCall(node: Record<string, unknown>): boolean {
  const callee = object(node.callee);
  return (
    node.type === "CallExpression" &&
    callee?.type === "MemberExpression" &&
    object(callee.object)?.type === "Identifier" &&
    object(callee.object)?.value === "Bun" &&
    object(callee.property)?.type === "Identifier" &&
    object(callee.property)?.value === "spawnSync"
  );
}

function identifierUsesAre(
  root: unknown,
  key: string | undefined,
  allowed: readonly Record<string, unknown>[],
): boolean {
  if (!key) return false;
  const uses = astNodes(root).filter((node) => identifierKey(node) === key);
  return uses.length === allowed.length && allowed.every((node) => uses.includes(node));
}

function unshadowedGlobalMemberCalls(
  module: Record<string, unknown>,
  name: string,
  property: string,
): Record<string, unknown>[] | undefined {
  const key = `${name}:1`;
  const calls = astNodes(module).filter((node) => memberCallArguments(node, key, property));
  const members = calls.map((call) => object(object(call.callee)?.object));
  const valid = members.filter((node): node is Record<string, unknown> => node !== undefined);
  return valid.length === calls.length && identifierUsesAre(module, key, valid) ? calls : undefined;
}

function nativeWidthModuleBindingsVerified(
  module: Record<string, unknown>,
  pathBinding: ReturnType<typeof defaultImportBinding>,
  fsBinding: ReturnType<typeof defaultImportBinding>,
  repository: ReturnType<typeof namedCallInitializer>,
  actualSource: ReturnType<typeof namedCallInitializer>,
  child: ReturnType<typeof namedCallInitializer>,
): boolean {
  const objectKeyCalls = unshadowedGlobalMemberCalls(module, "Object", "keys");
  const paired = functionNamed(module, "inspectNativeWidthConsumerFacts");
  const reader = functionNamed(module, "readNativeWidthPhysicalInputs");
  const globalEscape = astNodes(module).some(
    (node) =>
      node.type === "Identifier" &&
      ["Reflect", "globalThis", "global", "window", "self"].includes(String(node.value)),
  );
  if (
    !pathBinding ||
    !fsBinding ||
    !repository ||
    !actualSource ||
    !child ||
    !paired ||
    !reader ||
    objectKeyCalls?.length !== 2
  )
    return false;
  // 新しいhelper内の参照は有限ASTで拘束し、他のmodule領域へのescapeは認めない。
  const helperUses = (key: string) =>
    [paired, reader].flatMap((scope) =>
      astNodes(scope).filter((node) => identifierKey(node) === key),
    );
  return (
    !globalEscape &&
    identifierUsesAre(module, pathBinding.key, [
      pathBinding.local,
      repository.memberObject,
      ...helperUses(pathBinding.key),
    ]) &&
    identifierUsesAre(module, fsBinding.key, [
      fsBinding.local,
      actualSource.memberObject,
      ...helperUses(fsBinding.key),
    ]) &&
    identifierUsesAre(module, "Bun:1", [child.memberObject, ...helperUses("Bun:1")])
  );
}

export {
  bunSpawnSyncCall,
  identifierUsesAre,
  namedCallInitializer,
  nativeWidthModuleBindingsVerified,
};
