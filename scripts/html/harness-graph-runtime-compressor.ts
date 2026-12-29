import { version as swcVersion } from "@swc/core";
import { astNodes, identifierKey } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import { reviewedUnitSourceMatches } from "./harness-graph-native-unit";
import { processBindings, processMethod } from "./harness-graph-process-bindings";
import {
  CHROME_FONT_IDENTITY_PROBE,
  canonicalNativeUnitAstDigest,
  RUNTIME_ASSET_COMPRESSOR_UNIT_PROGRAM,
} from "./harness-graph-programs";
import {
  callArguments,
  functionNamed,
  importKey,
  memberOf,
  parameterKey,
} from "./harness-graph-syntax";
import { literal, object } from "./harness-graph-values";

function runtimeAssetCompressorUnitCall(
  module: Record<string, unknown>,
  source: string,
  context: SourceCodeContext | undefined,
): Record<string, unknown> | undefined {
  const program = RUNTIME_ASSET_COMPRESSOR_UNIT_PROGRAM;
  if (
    context?.name !== program.caller ||
    context.importer !== undefined ||
    !reviewedUnitSourceMatches(source, module, program, "caller")
  )
    return undefined;
  const wrapper = context.read(program.wrapper);
  const calls = astNodes(module).filter(
    (node) => node.type === "CallExpression" && memberOf(node.callee, "Bun:1", "spawn"),
  );
  const runner = functionNamed(module, "runCompressorCli");
  if (
    wrapper === undefined ||
    !reviewedUnitSourceMatches(wrapper, undefined, program, "wrapper") ||
    calls.length !== 1 ||
    !runner ||
    !runtimeAssetCompressorLaunchShape(module, calls[0], runner) ||
    !runtimeAssetCompressorArgvVectors(module)
  )
    return undefined;
  context.onUnitBinding?.({
    proofKind: "reviewed-canonical-unit-source",
    artifactVerified: false,
    caller: program.caller,
    callerSourceSha256: program.callerSourceSha256,
    callerAstSha256: program.callerAstSha256,
    wrapper: program.wrapper,
    wrapperSourceSha256: program.wrapperSourceSha256,
    wrapperAstSha256: program.wrapperAstSha256,
    swcVersion: program.swcVersion,
    executions: [
      {
        kind: "unit-runtime-asset-compressor-cli",
        executable: "process.execPath",
        script: "scripts/runtime-assets/runtime-package-asset-compressor.ts",
        argv: [
          ["--write", "--zenuml-only"],
          ["--zenuml-only", "--check"],
          ["--check", "--zenuml-only"],
        ],
        cwd: "temporaryRoot()",
        stdio: { stdout: "pipe", stderr: "pipe" },
      },
    ],
  });
  return calls[0];
}

function chromeFontIdentityProbeCall(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): Record<string, unknown> | undefined {
  const importer = context?.importer;
  if (
    context?.name !== CHROME_FONT_IDENTITY_PROBE.module ||
    !CHROME_FONT_IDENTITY_PROBE.importers.some((candidate) => candidate === importer) ||
    swcVersion !== CHROME_FONT_IDENTITY_PROBE.swcVersion
  )
    return undefined;
  const probe = functionNamed(module, CHROME_FONT_IDENTITY_PROBE.functionName);
  if (
    !probe ||
    canonicalNativeUnitAstDigest(probe, ["start", "end"]) !==
      CHROME_FONT_IDENTITY_PROBE.functionAstSha256
  )
    return undefined;
  const processes = processBindings(module);
  const calls = astNodes(probe).filter((node) => {
    if (node.type !== "CallExpression") return false;
    const method = processMethod(object(node.callee), processes);
    return method?.api === "node" && method.method === "spawnSync";
  });
  return calls.length === 1 ? calls[0] : undefined;
}

function runtimeAssetCompressorLaunchShape(
  module: Record<string, unknown>,
  spawn: Record<string, unknown> | undefined,
  runner: Record<string, unknown>,
): boolean {
  const args = Array.isArray(spawn?.arguments) ? spawn.arguments : [];
  const command = object(object(args[0])?.expression);
  const elements = Array.isArray(command?.elements) ? command.elements : [];
  const scriptCall = object(object(elements[2])?.expression);
  const fileURLToPath = importKey(module, "node:url", "fileURLToPath");
  const url = object(callArguments(scriptCall, fileURLToPath)?.[0]);
  const urlArgs = Array.isArray(url?.arguments) ? url.arguments : [];
  const meta = object(object(urlArgs[1])?.expression);
  const options = object(object(args[1])?.expression);
  const properties = Array.isArray(options?.properties)
    ? options.properties.map(object).filter((item): item is Record<string, unknown> => !!item)
    : [];
  const option = (name: string) =>
    properties.find((item) => item.type === "KeyValueProperty" && object(item.key)?.value === name);
  const root = parameterKey(runner, 0);
  const argsParameter = parameterKey(runner, 1);
  return (
    args.length === 2 &&
    command?.type === "ArrayExpression" &&
    elements.length === 4 &&
    memberOf(object(elements[0])?.expression, "process:1", "execPath") &&
    literal(object(elements[1])?.expression) === "run" &&
    scriptCall?.type === "CallExpression" &&
    identifierKey(scriptCall.callee) === fileURLToPath &&
    url?.type === "NewExpression" &&
    object(url.callee)?.value === "URL" &&
    urlArgs.length === 2 &&
    literal(object(urlArgs[0])?.expression) === "./runtime-package-asset-compressor.ts" &&
    meta?.type === "MemberExpression" &&
    object(meta.object)?.kind === "import.meta" &&
    object(meta.property)?.value === "url" &&
    !!object(elements[3])?.spread &&
    identifierKey(object(elements[3])?.expression) === argsParameter &&
    properties.length === 3 &&
    identifierKey(option("cwd")?.value) === root &&
    literal(option("stdout")?.value) === "pipe" &&
    literal(option("stderr")?.value) === "pipe"
  );
}

function runtimeAssetCompressorArgvVectors(
  module: Record<string, unknown>,
): string[][] | undefined {
  const runner = functionNamed(module, "runCompressorCli");
  const runnerKey = identifierKey(runner?.identifier);
  const rootKey = parameterKey(runner, 0);
  const calls = astNodes(module).filter(
    (node) => node.type === "CallExpression" && identifierKey(node.callee) === runnerKey,
  );
  if (!runnerKey || !rootKey || calls.length !== 3) return undefined;
  const vectors = calls.map((call) => {
    const args = callArguments(call, runnerKey);
    const array = object(args?.[1]);
    const elements = Array.isArray(array?.elements) ? array.elements : [];
    if (args?.length !== 2 || object(args[0])?.value !== "root" || elements.length !== 2)
      return undefined;
    const values = elements.map((item) => literal(object(item)?.expression));
    return values.every((value): value is string => typeof value === "string") ? values : undefined;
  });
  const expected = [
    ["--write", "--zenuml-only"],
    ["--zenuml-only", "--check"],
    ["--check", "--zenuml-only"],
  ];
  return vectors.every(
    (vector, index) =>
      vector !== undefined && JSON.stringify(vector) === JSON.stringify(expected[index]),
  )
    ? (vectors as string[][])
    : undefined;
}

export { chromeFontIdentityProbeCall, runtimeAssetCompressorUnitCall };
