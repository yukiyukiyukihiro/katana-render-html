import { astNodes, identifierKey } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import { defaultImportBinding, importMetaDirectory } from "./harness-graph-import-bindings";
import {
  bunSpawnSyncCall,
  namedCallInitializer,
  nativeWidthModuleBindingsVerified,
} from "./harness-graph-spawn-bindings";
import { functionNamed, parameterKey } from "./harness-graph-syntax";
import { literal, object } from "./harness-graph-values";
import {
  nativeWidthDirectSpawnVerified,
  nativeWidthLocalBindingsVerified,
  nativeWidthSpawnArgumentsVerified,
} from "./harness-graph-width-arguments";
import { NATIVE_WIDTH_HASH_CALLER } from "./harness-graph-width-facts";

function nativeWidthHashCall(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): Record<string, unknown> | undefined {
  if (context?.name !== NATIVE_WIDTH_HASH_CALLER) return undefined;
  const fn = functionNamed(module, "inspectNativeWidthHashFacts");
  if (
    !fn ||
    astNodes(module).filter(
      (node) =>
        node.type === "FunctionDeclaration" &&
        identifierKey(node.identifier) === identifierKey(fn.identifier),
    ).length !== 1
  )
    return undefined;
  const path = defaultImportBinding(module, "node:path");
  const fs = defaultImportBinding(module, "node:fs");
  const sourceRoot = parameterKey(fn, 0);
  const repository = namedCallInitializer(fn, "repositoryRoot", path?.key, "resolve");
  const actualSource = namedCallInitializer(fn, "actualSourceRoot", fs?.key, "realpathSync");
  const child = namedCallInitializer(fn, "child", "Bun:1", "spawnSync");
  const calls = astNodes(fn).filter(bunSpawnSyncCall);
  const call = calls.length === 1 && child && child.call === calls[0] ? child.call : undefined;
  const sourcePath = repository?.args;
  const sourceCanonical = actualSource?.args;
  if (
    !repository ||
    !actualSource ||
    !child ||
    repository.index !== 0 ||
    actualSource.index !== 1 ||
    !nativeWidthModuleBindingsVerified(module, path, fs, repository, actualSource, child) ||
    !nativeWidthDirectSpawnVerified(fn, child, call)
  )
    return undefined;
  const args = Array.isArray(call.arguments) ? call.arguments : [];
  const command = object(object(args[0])?.expression);
  const argv = Array.isArray(command?.elements) ? command.elements : [];
  const argvValues = argv.map((item) => object(object(item)?.expression));
  const options = object(object(args[1])?.expression);
  const properties = Array.isArray(options?.properties) ? options.properties.map(object) : [];
  const cwd = properties.find((item) => object(item?.key)?.value === "cwd");
  if (
    sourcePath?.length !== 2 ||
    !importMetaDirectory(sourcePath[0]) ||
    literal(sourcePath[1]) !== "../.." ||
    !nativeWidthLocalBindingsVerified(
      fn,
      sourceRoot,
      sourceCanonical,
      repository,
      actualSource,
      argvValues,
      cwd,
    ) ||
    !nativeWidthSpawnArgumentsVerified(call, repository, actualSource)
  )
    return undefined;
  return call;
}

export { nativeWidthHashCall };
