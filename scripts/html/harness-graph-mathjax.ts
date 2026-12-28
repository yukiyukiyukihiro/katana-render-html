import { astNodes, identifierKey } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import {
  FACTS_CARGO_GUARD_SOURCE,
  guardedFactsRecipeVerified,
} from "./harness-graph-classic-recipes";
import { factsDeclarationsVerified } from "./harness-graph-facts-declarations";
import { defaultImportBinding, memberCallArguments } from "./harness-graph-import-bindings";
import {
  bunSpawnSyncCall,
  identifierUsesAre,
  namedCallInitializer,
} from "./harness-graph-spawn-bindings";
import { functionNamed, importKey } from "./harness-graph-syntax";
import { object } from "./harness-graph-values";

const MATHJAX_FACTS_CALLER = "scripts/runtime-bundles/runtime-unused-mathjax.ts";
// 既存MathJaxの一root producerと実13facts/入力・範囲validatorだけを拘束する。
const MATHJAX_FACTS_AST = {
  MATHJAX_RUST_FACTS_SCHEMA: "a603a05d5530071950bdd17700f8f9571c59ec09022c0c504cf7911a8e477a10",
  MATHJAX_RUST_FACT_IDS: "df56d3699a8db1732c9f1e8c741bc5a521cc865880e37d90b7f55500ee45665c",
  MATHJAX_RUST_FACT_PATHS: "a3c4ce80f8b89bb031fa984a32313c29cbe7381332fa2fe28f0f226e5a8370db",
  MATHJAX_RUST_INPUT_PATHS: "2073234d2df9dc0850ef311aff4a6065f9fab0830da28d8c3f33013dc439c0f3",
  rustFactRangeSchema: "1fab1e7e72ee9daba05111c8f8e2d7e65d7f618703261af7816fa65f8f595192",
  mathJaxRustFactsSchema: "59848a48a6d7309a47c78e8077472d65307cd604f4d7fbbad1e14c5ffc791ed6",
  validateMathJaxRustFacts: "5a4908836b4b7cc3137e3aacfa5fd79a52ca4fe20c281b60d6b6670096eabfb7",
  validateMathJaxRustFactRange: "68d6a7e42d70fdb78d7f703eaa0796217b6a41f2e8258c0f379f1ab0436eb1ce",
  parseMathJaxRustFactsOutput: "eb1c1d482ad062557db51596807cc13c1802818987c1e6b526c07a72a3c4bfec",
  inspectMathJaxRustFacts: "74e0bda24cf1301b2095e8278c1851180b2edd7aee709f61d4d2bfced16d339e",
  safeRelative: "a13a33316a5eac5fd7a1fabe62d02911f117688e460a65a6fe6469762f3d5e03",
  readSource: "e90b6e2f1699171640220d66e1237ed827a1dd443a200ad90e58ebc63673f3a3",
  readMathJaxOwnedAuditEvidence: "029960f4ab929dd954368b63f5a73078fec954c1a16dd5cd1eb038cbdddde95f",
} as const;

function factsPathBindingVerified(module: Record<string, unknown>): boolean {
  const binding = defaultImportBinding(module, "node:path");
  if (!binding) return false;
  const nodes = astNodes(module);
  const calls = nodes.filter((node) => node.type === "CallExpression");
  const members = nodes.filter(
    (node) => node.type === "MemberExpression" && identifierKey(node.object) === binding.key,
  );
  const allowed = members.filter((member) => {
    const property = object(member.property);
    if (property?.type !== "Identifier") return false;
    if (property.value === "sep") return true;
    if (["posix", "win32"].includes(String(property.value)))
      return calls.some(
        (call) =>
          object(object(call.callee)?.object) === member &&
          ["isAbsolute", "normalize"].includes(
            String(object(object(call.callee)?.property)?.value),
          ),
      );
    return (
      ["resolve", "join", "relative", "isAbsolute"].includes(String(property.value)) &&
      calls.some((call) => call.callee === member)
    );
  });
  const writes = nodes.some(
    (node) =>
      ["AssignmentExpression", "UpdateExpression"].includes(String(node.type)) &&
      astNodes(node.type === "AssignmentExpression" ? node.left : node.argument).some(
        (target) => identifierKey(target) === binding.key,
      ),
  );
  return (
    !writes &&
    allowed.length === members.length &&
    identifierUsesAre(module, binding.key, [
      binding.local,
      ...allowed
        .map((member) => object(member.object))
        .filter((node): node is Record<string, unknown> => node !== undefined),
    ])
  );
}

function mathjaxFactsCall(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): Record<string, unknown> | undefined {
  if (
    context?.name !== MATHJAX_FACTS_CALLER ||
    !factsDeclarationsVerified(module, MATHJAX_FACTS_AST) ||
    !factsPathBindingVerified(module)
  )
    return undefined;
  if (
    astNodes(module).some(
      (node) =>
        node.type === "Identifier" &&
        identifierKey(node) === `${String(node.value)}:1` &&
        ["Reflect", "globalThis", "global", "window", "self"].includes(String(node.value)),
    )
  )
    return undefined;
  const justfile = context.read("Justfile");
  if (
    !justfile ||
    !guardedFactsRecipeVerified(justfile, "mathjax-consumer-facts") ||
    context.read(FACTS_CARGO_GUARD_SOURCE) === undefined
  )
    return undefined;
  const fn = functionNamed(module, "inspectMathJaxRustFacts");
  if (!fn) return undefined;
  const fs = defaultImportBinding(module, "node:fs");
  const repository = namedCallInitializer(fn, "repositoryRoot", fs?.key, "realpathSync");
  const child = namedCallInitializer(fn, "child", "Bun:1", "spawnSync");
  const calls = astNodes(module).filter(bunSpawnSyncCall);
  if (
    !fs ||
    !repository ||
    !child ||
    repository.index !== 0 ||
    child.index !== 1 ||
    calls.length !== 1 ||
    calls[0] !== child.call ||
    !identifierUsesAre(module, "Bun:1", [child.memberObject])
  )
    return undefined;
  const fsCalls = astNodes(module)
    .flatMap((node) => {
      const callee = object(node.callee);
      return ["realpathSync", "lstatSync", "readFileSync"].some((method) =>
        memberCallArguments(node, fs.key, method),
      )
        ? [object(callee?.object)]
        : [];
    })
    .filter((node): node is Record<string, unknown> => node !== undefined);
  if (
    !identifierUsesAre(module, fs.key, [fs.local, ...fsCalls]) ||
    !importKey(module, "./runtime-unused-origin", "physicalUnusedSource") ||
    !importKey(module, "./runtime-unused-source-map", "Lines") ||
    !importKey(module, "zod", "z")
  )
    return undefined;
  return child.call;
}

export { MATHJAX_FACTS_CALLER, mathjaxFactsCall };
