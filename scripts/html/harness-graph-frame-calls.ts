import { astNodes, identifierKey } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import { classicFactsCall } from "./harness-graph-classic-facts";
import { nativeMemberChain } from "./harness-graph-environment";
import {
  namedMemberChain,
  nativeFrameArgvElements,
  nativeFrameMutatesArgv,
  nativeFrameParametersAreSafe,
} from "./harness-graph-frame-parameters";
import { nativeParameterKey } from "./harness-graph-html-arguments";
import { mathjaxFactsCall } from "./harness-graph-mathjax";
import {
  chromeFontIdentityProbeCall,
  runtimeAssetCompressorUnitCall,
} from "./harness-graph-runtime-compressor";
import { identifierUsesAre } from "./harness-graph-spawn-bindings";
import { functionNamed, memberOf } from "./harness-graph-syntax";
import type { DomainProcessRoute } from "./harness-graph-traversal";
import { object } from "./harness-graph-values";
import { nativeWidthConsumerFactsCall } from "./harness-graph-width-facts";
import { nativeWidthHashCall } from "./harness-graph-width-hash";

function registeredProcessRoute(
  module: Record<string, unknown>,
  source: string,
  context: SourceCodeContext | undefined,
): DomainProcessRoute | undefined {
  const mathjaxCall = mathjaxFactsCall(module, context);
  if (mathjaxCall) return { mathjaxFactsCall: mathjaxCall };
  const classicCall = classicFactsCall(module, context);
  if (classicCall) return { classicFactsCall: classicCall };
  const nativeWidthCall = nativeWidthHashCall(module, context);
  const nativeWidthConsumerCall = nativeWidthConsumerFactsCall(module, context);
  if (nativeWidthCall && nativeWidthConsumerCall)
    return { nativeWidthCall, nativeWidthConsumerCall };
  if (nativeWidthCall || nativeWidthConsumerCall) return undefined;
  const chromeFontProbe = chromeFontIdentityProbeCall(module, context);
  if (chromeFontProbe) return { chromeFontIdentityProbeCall: chromeFontProbe };
  const compressorCall = runtimeAssetCompressorUnitCall(module, source, context);
  if (compressorCall) return { unitProgramCall: compressorCall };
  const nativeFrameCall = nativeFrameCaptureCall(module, context);
  return nativeFrameCall ? { nativeFrameCall } : undefined;
}

function nativeFrameCaptureCall(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): Record<string, unknown> | undefined {
  if (context?.name !== "scripts/mermaid/native-frame-evidence.ts") return undefined;
  const capture = functionNamed(module, "captureRow");
  if (!capture) return undefined;
  const calls = astNodes(capture).filter(
    (node) => node.type === "CallExpression" && memberOf(object(node.callee), "Bun:1", "spawnSync"),
  );
  const call = calls.length === 1 ? calls[0] : undefined;
  if (!call || !nativeFrameCaptureShape(capture, call)) return undefined;
  return call;
}

function nativeFrameCaptureShape(
  fn: Record<string, unknown>,
  call: Record<string, unknown>,
): boolean {
  const args = Array.isArray(call.arguments) ? call.arguments : [];
  const argvArgument = object(object(args[0])?.expression);
  const argvDeclaration = nativeFrameConstVariable(fn, "argv");
  const argvIdentifier = object(argvDeclaration?.id);
  const argvArray = object(argvDeclaration?.init);
  const elements: Record<string, unknown>[] = Array.isArray(argvArray?.elements)
    ? argvArray.elements
        .map(object)
        .filter((element): element is Record<string, unknown> => !!element)
    : [];
  if (
    args.length !== 2 ||
    !argvArgument ||
    argvArgument?.type !== "Identifier" ||
    argvArgument.value !== "argv" ||
    !argvDeclaration ||
    !argvIdentifier ||
    argvIdentifier.type !== "Identifier" ||
    elements.length !== 13 ||
    elements.some((element) => element?.type === "SpreadElement" || element?.spread != null) ||
    !nativeFrameArgvElements(fn, elements)
  )
    return false;
  const argvKey = identifierKey(argvDeclaration.id);
  const returnedArgv = astNodes(fn)
    .filter((node) => node.type === "ReturnStatement")
    .flatMap((node) => astNodes(node.argument))
    .find((node) => identifierKey(node) === argvKey);
  if (
    !argvKey ||
    !returnedArgv ||
    !identifierUsesAre(fn, argvKey, [argvIdentifier, argvArgument, returnedArgv]) ||
    nativeFrameMutatesArgv(fn, argvKey) ||
    !nativeFrameParametersAreSafe(fn)
  )
    return false;
  const options = object(object(args[1])?.expression);
  const properties = Array.isArray(options?.properties)
    ? options.properties.map(object).filter((value): value is Record<string, unknown> => !!value)
    : [];
  const property = (name: string) =>
    properties.find(
      (entry) =>
        entry.type === "KeyValueProperty" &&
        object(entry.key)?.type === "Identifier" &&
        object(entry.key)?.value === name,
    );
  return (
    properties.length === 2 &&
    nativeFrameMemberChain(object(property("cwd")?.value), nativeParameterKey(fn, 0), "root") &&
    namedMemberChain(object(property("env")?.value), ["process", "env"])
  );
}

function nativeFrameConstVariable(
  fn: Record<string, unknown>,
  name: string,
): Record<string, unknown> | undefined {
  const declarations = astNodes(fn).flatMap((node) =>
    node.type === "VariableDeclaration" && node.kind === "const" && Array.isArray(node.declarations)
      ? node.declarations.map(object).filter((value): value is Record<string, unknown> => !!value)
      : [],
  );
  const matches = declarations.filter((declaration) => object(declaration.id)?.value === name);
  return matches.length === 1 ? matches[0] : undefined;
}

function nativeFrameVariableKey(fn: Record<string, unknown>, name: string): string | undefined {
  const declaration = nativeFrameConstVariable(fn, name);
  return declaration ? identifierKey(declaration.id) : undefined;
}

function nativeFrameStringMember(
  value: unknown,
  key: string | undefined,
  property: string,
): boolean {
  const call = object(value);
  const args = Array.isArray(call?.arguments) ? call.arguments : [];
  return (
    call?.type === "CallExpression" &&
    identifierKey(call.callee) === "String:1" &&
    args.length === 1 &&
    nativeFrameMemberChain(object(args[0])?.expression, key, property)
  );
}

function nativeFrameMemberChain(
  value: unknown,
  key: string | undefined,
  ...properties: string[]
): boolean {
  return key !== undefined && nativeMemberChain(value, [key, ...properties]);
}

export {
  nativeFrameMemberChain,
  nativeFrameStringMember,
  nativeFrameVariableKey,
  registeredProcessRoute,
};
