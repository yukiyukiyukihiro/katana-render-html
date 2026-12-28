import { astNodes } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import {
  FACTS_CARGO_GUARD_SOURCE,
  guardedFactsRecipeVerified,
} from "./harness-graph-classic-recipes";
import { classicFactsShapesVerified } from "./harness-graph-facts-declarations";
import { defaultImportBinding, memberCallArguments } from "./harness-graph-import-bindings";
import {
  bunSpawnSyncCall,
  identifierUsesAre,
  namedCallInitializer,
} from "./harness-graph-spawn-bindings";
import { functionNamed } from "./harness-graph-syntax";
import { object } from "./harness-graph-values";
import { nativeWidthSpawnArgumentsVerified } from "./harness-graph-width-arguments";

const CLASSIC_FACTS_CALLER = "scripts/runtime-bundles/runtime-unused-rust-classic.ts";
// 実readerと入力検証helperの有限ASTに限定し、未知の前処理や終了文を認定しない。

function classicFactsCall(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): Record<string, unknown> | undefined {
  if (context?.name !== CLASSIC_FACTS_CALLER || !classicFactsShapesVerified(module))
    return undefined;
  const justfile = context.read("Justfile");
  if (
    !justfile ||
    !guardedFactsRecipeVerified(justfile, "mermaid-classic-script-facts") ||
    context.read(FACTS_CARGO_GUARD_SOURCE) === undefined
  )
    return undefined;
  const fn = functionNamed(module, "inspectRustClassicScriptFacts");
  if (!fn) return undefined;
  const path = defaultImportBinding(module, "node:path");
  const fs = defaultImportBinding(module, "node:fs");
  const repository = namedCallInitializer(fn, "repositoryRoot", fs?.key, "realpathSync");
  const actualSource = namedCallInitializer(fn, "actualSourceRoot", fs?.key, "realpathSync");
  const child = namedCallInitializer(fn, "child", "Bun:1", "spawnSync");
  const calls = astNodes(module).filter(bunSpawnSyncCall);
  if (
    !path ||
    !fs ||
    !repository ||
    !actualSource ||
    !child ||
    repository.index !== 0 ||
    actualSource.index !== 1 ||
    child.index !== 3 ||
    calls.length !== 1 ||
    calls[0] !== child.call ||
    !nativeWidthSpawnArgumentsVerified(
      child.call,
      repository,
      actualSource,
      "mermaid-classic-script-facts",
    )
  )
    return undefined;
  const allowed = (
    binding: string,
    imported: Record<string, unknown>,
    methods: readonly string[],
  ) => {
    const objects = astNodes(module)
      .flatMap((node) => {
        const callee = object(node.callee);
        return memberCallArguments(node, binding, String(object(callee?.property)?.value)) &&
          methods.includes(String(object(callee?.property)?.value))
          ? [object(callee?.object)]
          : [];
      })
      .filter((node): node is Record<string, unknown> => node !== undefined);
    return identifierUsesAre(module, binding, [imported, ...objects]);
  };
  if (
    !allowed(path.key, path.local, ["resolve", "join"]) ||
    !allowed(fs.key, fs.local, ["realpathSync", "lstatSync", "readFileSync"]) ||
    !identifierUsesAre(module, "Bun:1", [child.memberObject]) ||
    astNodes(module).some(
      (node) =>
        node.type === "Identifier" &&
        ["Reflect", "globalThis", "global", "window", "self"].includes(String(node.value)),
    )
  )
    return undefined;
  return child.call;
}

export { CLASSIC_FACTS_CALLER, classicFactsCall };
