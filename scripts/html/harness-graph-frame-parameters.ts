import { astNodes, identifierKey } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import {
  nativeFrameMemberChain,
  nativeFrameStringMember,
  nativeFrameVariableKey,
  registeredProcessRoute,
} from "./harness-graph-frame-calls";
import { nativeParameterKey } from "./harness-graph-html-arguments";
import { nativeBatchUnitRoute, nativeUnitRoute } from "./harness-graph-native-unit";
import {
  collectorSourceVerified,
  nativeProducerVerified,
  observerRouteVerified,
} from "./harness-graph-producer";
import { functionNamed, memberOf, parameterKey, unchangedParameter } from "./harness-graph-syntax";
import type { DomainProcessRoute } from "./harness-graph-traversal";
import { literal, object } from "./harness-graph-values";

function nativeFrameArgvElements(
  fn: Record<string, unknown>,
  elements: Record<string, unknown>[],
): boolean {
  const options = nativeParameterKey(fn, 0);
  const wrapperPath = nativeFrameVariableKey(fn, "wrapperPath");
  const outputDirectory = nativeFrameVariableKey(fn, "outputDirectory");
  const frame = nativeFrameVariableKey(fn, "frame");
  return (
    nativeFrameMemberChain(object(elements[0]?.expression), options, "probeBinary", "path") &&
    literal(object(elements[1]?.expression)) === "--input" &&
    identifierKey(object(elements[2]?.expression)) === wrapperPath &&
    literal(object(elements[3]?.expression)) === "--output" &&
    identifierKey(object(elements[4]?.expression)) === outputDirectory &&
    literal(object(elements[5]?.expression)) === "--width" &&
    nativeFrameStringMember(elements[6]?.expression, frame, "width") &&
    literal(object(elements[7]?.expression)) === "--height" &&
    nativeFrameStringMember(elements[8]?.expression, frame, "height") &&
    literal(object(elements[9]?.expression)) === "--scale" &&
    nativeFrameStringMember(elements[10]?.expression, options, "scale") &&
    literal(object(elements[11]?.expression)) === "--scroll-y" &&
    nativeFrameStringMember(elements[12]?.expression, options, "scrollY")
  );
}

function nativeFrameMutatesArgv(fn: Record<string, unknown>, key: string): boolean {
  return astNodes(fn).some((node) => {
    const callee = object(node.callee);
    return (
      (node.type === "AssignmentExpression" &&
        astNodes(node.left).some((target) => identifierKey(target) === key)) ||
      (node.type === "UpdateExpression" &&
        astNodes(node.argument).some((target) => identifierKey(target) === key)) ||
      (node.type === "CallExpression" &&
        callee?.type === "MemberExpression" &&
        memberOf(callee, key, String(object(callee.property)?.value)))
    );
  });
}

function nativeFrameParametersAreSafe(fn: Record<string, unknown>): boolean {
  const params = Array.isArray(fn.params) ? fn.params.map(object) : [];
  return (
    params.length === 2 &&
    object(object(params[0])?.pat)?.value === "options" &&
    object(object(params[1])?.pat)?.value === "slug" &&
    !astNodes(fn).some(
      (node) =>
        node.type === "VariableDeclaration" &&
        Array.isArray(node.declarations) &&
        node.declarations.some((declaration) =>
          ["options", "String", "Bun"].includes(String(object(object(declaration)?.id)?.value)),
        ),
    )
  );
}

function namedMemberChain(value: unknown, parts: string[]): boolean {
  let node = object(value);
  const properties: string[] = [];
  while (node?.type === "MemberExpression") {
    const property = object(node.property);
    if (property?.type !== "Identifier") return false;
    properties.push(String(property.value));
    node = object(node.object);
  }
  return (
    node?.type === "Identifier" &&
    node.value === parts[0] &&
    properties.reverse().join(".") === parts.slice(1).join(".")
  );
}

function domainProcessRoute(
  module: Record<string, unknown>,
  source: string,
  context?: SourceCodeContext,
): DomainProcessRoute {
  const factsRoute = registeredProcessRoute(module, source, context);
  if (factsRoute) return factsRoute;
  const nativeRoute = nativeProcessRoute(module, source, context);
  if (nativeRoute) return nativeRoute;
  if (context) {
    const unitBinary = nativeUnitRoute(module, source, context);
    if (unitBinary) return { unitBinary };
  }
  if (context?.name === "scripts/mermaid/raster-browser-observation.ts") {
    const collector = collectorSourceVerified(module);
    const request = collector ? observerRouteVerified(module, collector) : undefined;
    if (collector && request) return { observerRequest: request, collector };
  }
  return {};
}

function nativeProcessRoute(
  module: Record<string, unknown>,
  source: string,
  context?: SourceCodeContext,
): DomainProcessRoute | undefined {
  if (
    context?.name === "scripts/mermaid/native-cli-process.ts" &&
    context.importer === "scripts/mermaid/native-render-provenance.ts" &&
    nativeProducerVerified(context.read("scripts/mermaid/native-render-provenance.ts"))
  ) {
    const wrapper = functionNamed(module, "spawnNativeCli");
    const binary = parameterKey(wrapper, 0);
    return binary && unchangedParameter(wrapper, binary) ? { nativeBinary: binary } : {};
  }
  const batchUnitBinary = context ? nativeBatchUnitRoute(module, source, context) : undefined;
  if (batchUnitBinary) return { nativeBinary: batchUnitBinary };
  return undefined;
}

export {
  domainProcessRoute,
  namedMemberChain,
  nativeFrameArgvElements,
  nativeFrameMutatesArgv,
  nativeFrameParametersAreSafe,
};
