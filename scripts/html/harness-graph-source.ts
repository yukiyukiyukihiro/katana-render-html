import { parseSync } from "@swc/core";
import { astNodes, nodePathBindings } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import { gitSourceInventoryCalls, standardBiomeToolCommands } from "./harness-graph-biome";
import { processApiEscaped, reviewedBunSpyArguments } from "./harness-graph-bun-handles";
import { callCode } from "./harness-graph-calls";
import { CLASSIC_FACTS_CALLER } from "./harness-graph-classic-facts";
import { biomeContextCommand, typeScriptQueryCall } from "./harness-graph-compiler-tools";
import {
  drawioCandidateExecutions,
  duplicationFixtureExecutions,
} from "./harness-graph-fixture-execution";
import { semanticFixtureImports } from "./harness-graph-fixtures";
import { domainProcessRoute } from "./harness-graph-frame-parameters";
import {
  bindExternalCall,
  HOST_EVIDENCE_SOURCE_AST_SHA256,
  hostEvidenceSourceVerified,
} from "./harness-graph-host-evidence";
import { HTML_NATIVE_CONSUMERS } from "./harness-graph-html-arguments";
import { nativeConsumerCall } from "./harness-graph-html-consumers";
import { childCode } from "./harness-graph-interpreter";
import { MATHJAX_FACTS_CALLER } from "./harness-graph-mathjax";
import { processBindings } from "./harness-graph-process-bindings";
import { ownedRtkProxyDryRunCallVerified } from "./harness-graph-proxy";
import {
  callStaticBindings,
  executionBlocks,
  staticConstStringBindings,
} from "./harness-graph-static-scope";
import { appendSyntaxReferences, type DomainProcessRoute } from "./harness-graph-traversal";
import {
  literal,
  object,
  type ResolvedStaticBindings,
  type StaticStringBinding,
} from "./harness-graph-values";
import { NATIVE_WIDTH_HASH_CALLER } from "./harness-graph-width-facts";

export function sourceCode(source: string, context?: SourceCodeContext): string[] {
  return sourceCodeFromModule(
    source,
    context,
    parseSync(source, { syntax: "typescript", tsx: true }),
  );
}

function sourceCodeFromModule(
  source: string,
  context: SourceCodeContext | undefined,
  module: ReturnType<typeof parseSync>,
): string[] {
  const result: string[] = [];
  const moduleRecord = module as unknown as Record<string, unknown>;
  const bindings = nodePathBindings(moduleRecord);
  const processes = processBindings(moduleRecord);
  const preparedSource =
    context?.name !== undefined && hostEvidenceSourceVerified(context.name, source);
  if (
    context?.name &&
    Object.hasOwn(HOST_EVIDENCE_SOURCE_AST_SHA256, context.name) &&
    !preparedSource
  )
    result.push("!unresolved-executable");
  const spyArguments = reviewedBunSpyArguments(moduleRecord);
  const domain = domainProcessRoute(moduleRecord, source, context);
  if (unresolvedDomainRoute(context, domain)) result.push("!unresolved-executable");
  const nativeCall = nativeConsumerCall(moduleRecord, source, processes, context);
  if (HTML_NATIVE_CONSUMERS.some((entry) => entry.caller === context?.name) && !nativeCall)
    result.push("!unresolved-executable");
  const toolCall = typeScriptQueryCall(moduleRecord, context);
  const biomeCommand = biomeContextCommand(moduleRecord, context);
  const duplicationExecutions = duplicationFixtureExecutions(moduleRecord, context);
  result.push(...duplicationExecutions.errors);
  const fixtureImports = new Map([
    ...semanticFixtureImports(moduleRecord, context),
    ...duplicationExecutions.calls,
    ...drawioCandidateExecutions(moduleRecord, source, context, processes),
  ]);
  const ownedRtkProxyDryRunCalls = astNodes(moduleRecord).filter((node) =>
    ownedRtkProxyDryRunCallVerified(node, context, processes, moduleRecord),
  );
  const ownedRtkCapacityCalls = ownedRtkProxyDryRunCalls.filter((node) => {
    const args = Array.isArray(node.arguments) ? node.arguments : [];
    const elements = object(object(args[1])?.expression)?.elements;
    return (
      Array.isArray(elements) && literal(object(elements[1])?.expression) === "build-capacity-check"
    );
  });
  const registeredExternalCalls = new Set([
    ...standardBiomeToolCommands(moduleRecord, context),
    ...gitSourceInventoryCalls(moduleRecord, context),
    ...(ownedRtkProxyDryRunCalls.length === 2 && ownedRtkCapacityCalls.length === 1
      ? ownedRtkProxyDryRunCalls
      : []),
  ]);
  const standardBiomeCommand = biomeContextCommand(
    moduleRecord,
    context,
    "collectStandardUnusedRawBiome",
  );
  if (context?.name === "scripts/quality/owned-type-projects.ts" && !toolCall)
    result.push("!unresolved-executable");
  if (context?.name === "scripts/runtime-bundles/runtime-unused-check.ts" && !biomeCommand)
    result.push("!unresolved-executable");
  let staticContext:
    | { blocks: WeakMap<object, object>; bindings: Map<string, StaticStringBinding> }
    | undefined;
  const staticForCall = (node: Record<string, unknown>): ResolvedStaticBindings => {
    if (!staticContext) {
      const blocks = executionBlocks(moduleRecord);
      staticContext = { blocks, bindings: staticConstStringBindings(moduleRecord, blocks) };
    }
    return callStaticBindings(node, staticContext.bindings, staticContext.blocks);
  };
  const regularCallReferences = (node: Record<string, unknown>): string[] => {
    if (node === biomeCommand?.call)
      return childCode(biomeCommand.array, bindings, staticForCall(node));
    if (node === standardBiomeCommand?.call) return [];
    const references = callCode(node, bindings, () => staticForCall(node), processes, domain);
    return preparedSource
      ? references.filter((name) => name !== "!unresolved-executable")
      : references;
  };
  const externalToolReferences = (node: Record<string, unknown>): string[] =>
    bindExternalCall(node, toolCall, moduleRecord, source, context)
      ? []
      : ["!unresolved-external-tool"];
  const referencesForCall = (node: Record<string, unknown>): string[] => {
    if (fixtureImports.has(node)) return fixtureImports.get(node) ?? [];
    if (registeredExternalCalls.has(node)) return [];
    if (nativeCall?.calls.has(node)) return [nativeCall.entrypoint];
    if (node === toolCall) return externalToolReferences(node);
    return regularCallReferences(node);
  };
  appendSyntaxReferences(
    result,
    moduleRecord,
    referencesForCall,
    ({ node, parent, grandparent }) =>
      !preparedSource &&
      !spyArguments.has(node) &&
      processApiEscaped(node, parent, grandparent, processes),
  );
  return result;
}

function unresolvedDomainRoute(
  context: SourceCodeContext | undefined,
  domain: DomainProcessRoute,
): boolean {
  const name = context?.name;
  return [
    [name === NATIVE_WIDTH_HASH_CALLER, !domain.nativeWidthCall && !domain.nativeWidthConsumerCall],
    [name === CLASSIC_FACTS_CALLER, !domain.classicFactsCall],
    [name === MATHJAX_FACTS_CALLER, !domain.mathjaxFactsCall],
    [name === "scripts/mermaid/native-frame-evidence.ts", !domain.nativeFrameCall],
  ].some(([matched, missing]) => matched === true && missing === true);
}

export { sourceCodeFromModule };
