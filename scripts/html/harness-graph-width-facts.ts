import { astNodes, identifierKey } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import { guardedFactsRecipeVerified } from "./harness-graph-classic-recipes";
import { factsDeclarationsVerified } from "./harness-graph-facts-declarations";
import { defaultImportBinding } from "./harness-graph-import-bindings";
import { bunSpawnSyncCall, namedCallInitializer } from "./harness-graph-spawn-bindings";
import { functionNamed, importKey } from "./harness-graph-syntax";
import { nativeWidthSpawnArgumentsVerified } from "./harness-graph-width-arguments";

const NATIVE_WIDTH_HASH_CALLER = "scripts/runtime-bundles/runtime-unused-native-width-hash.ts";

const NATIVE_WIDTH_CONSUMER_AST = {
  readNativeWidthPhysicalInputs: "40e1e85daf01047b426729d6ac8806afb14f617f5789929c756eee9f7de9306e",
  requireSourceSubset: "abe613fc9fba49248ca4e10032fa6ad3087ce85e9bf661c44795cb7ef3b93ccf",
  assertStablePhysicalInputs: "c2610c33fdfc7380a65aeb44cfadf19af1c193fd86cc5b6bef76919e690498a5",
  validateNativeWidthHashFacts: "fc55ae82042fc306cecb5b8e0499313415b97919645ea54422637b37123f7ddc",
  parseNativeWidthHashFactsOutput:
    "93fb8ae9308e22324620741fb915b5e8e81be83e075c85cae457147959a2d16a",
  inspectNativeWidthConsumerFacts:
    "0d86e57bc151ae8f9e4da0f2623a5093505724ee2e1010c6fda46fb4f8d4ee74",
} as const;

function nativeWidthConsumerFactsVerified(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): boolean {
  if (context?.name !== NATIVE_WIDTH_HASH_CALLER) return false;
  if (!factsDeclarationsVerified(module, NATIVE_WIDTH_CONSUMER_AST)) return false;
  const fn = functionNamed(module, "inspectNativeWidthConsumerFacts");
  if (!fn) return false;
  const path = defaultImportBinding(module, "node:path");
  const fs = defaultImportBinding(module, "node:fs");
  const repository = namedCallInitializer(fn, "repositoryRoot", path?.key, "resolve");
  const actualSource = namedCallInitializer(fn, "actualSourceRoot", fs?.key, "realpathSync");
  const child = namedCallInitializer(fn, "child", "Bun:1", "spawnSync");
  const calls = astNodes(fn).filter(bunSpawnSyncCall);
  const classicReader = importKey(module, "./runtime-unused-rust-classic", "physicalInputs");
  const nativeReader = identifierKey(
    functionNamed(module, "readNativeWidthPhysicalInputs")?.identifier,
  );
  const physicalCalls = (key: string | undefined) =>
    key
      ? astNodes(fn).filter(
          (node) => node.type === "CallExpression" && identifierKey(node.callee) === key,
        )
      : [];
  const classicReads = physicalCalls(classicReader);
  const nativeReads = physicalCalls(nativeReader);
  const justfile = context.read("Justfile");
  return (
    !!fn &&
    !!path &&
    !!fs &&
    !!repository &&
    !!actualSource &&
    !!child &&
    repository.index === 0 &&
    actualSource.index === 1 &&
    calls.length === 1 &&
    calls[0] === child.call &&
    nativeWidthSpawnArgumentsVerified(
      child.call,
      repository,
      actualSource,
      "native-width-classic-facts",
    ) &&
    classicReads.length === 2 &&
    nativeReads.length === 2 &&
    !!justfile &&
    guardedFactsRecipeVerified(justfile, "native-width-classic-facts") &&
    !!importKey(module, "./runtime-unused-rust-classic", "validateOutput") &&
    !!functionNamed(module, "validateNativeWidthHashFacts")
  );
}

function nativeWidthConsumerFactsCall(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): Record<string, unknown> | undefined {
  if (!nativeWidthConsumerFactsVerified(module, context)) return undefined;
  const fn = functionNamed(module, "inspectNativeWidthConsumerFacts");
  if (!fn) return undefined;
  const fs = defaultImportBinding(module, "node:fs");
  const child = namedCallInitializer(fn, "child", "Bun:1", "spawnSync");
  const calls = fn ? astNodes(fn).filter(bunSpawnSyncCall) : [];
  return fs && child && calls.length === 1 && child.call === calls[0] ? child.call : undefined;
}

export { NATIVE_WIDTH_HASH_CALLER, nativeWidthConsumerFactsCall };
