import { parseSync, version as swcVersion } from "@swc/core";
import { astNodes, identifierKey } from "./harness-graph-ast";
import type { SourceCodeContext } from "./harness-graph-bindings";
import {
  canonicalNativeUnitAstDigest,
  NATIVE_BATCH_UNIT_CALLER,
  NATIVE_UNIT_PROGRAM,
  sourceDigest,
} from "./harness-graph-programs";
import { functionNamed, importKey, parameterKey, unchangedParameter } from "./harness-graph-syntax";

function nativeUnitProgramVerified(
  module: Record<string, unknown>,
  source: string,
  context: SourceCodeContext,
): boolean {
  if (!reviewedUnitSourceMatches(source, module, NATIVE_UNIT_PROGRAM, "wrapper")) return false;
  const caller = context.importerSource;
  if (
    caller === undefined ||
    caller !== context.read(NATIVE_UNIT_PROGRAM.caller) ||
    !reviewedUnitSourceMatches(caller, undefined, NATIVE_UNIT_PROGRAM, "caller")
  )
    return false;
  return true;
}

function reviewedUnitSourceMatches(
  source: string,
  module: unknown,
  program: {
    wrapperSourceSha256: string;
    wrapperAstSha256: string;
    callerSourceSha256: string;
    callerAstSha256: string;
    swcVersion: string;
  },
  role: "wrapper" | "caller",
): boolean {
  const expectedSource =
    role === "wrapper" ? program.wrapperSourceSha256 : program.callerSourceSha256;
  const expectedAst = role === "wrapper" ? program.wrapperAstSha256 : program.callerAstSha256;
  if (sourceDigest(source) !== expectedSource || swcVersion !== program.swcVersion) return false;
  try {
    const ast = module ?? parseSync(source, { syntax: "typescript", tsx: true });
    return canonicalNativeUnitAstDigest(ast) === expectedAst;
  } catch {
    return false;
  }
}

function nativeUnitRoute(
  module: Record<string, unknown>,
  source: string,
  context: SourceCodeContext,
): string | undefined {
  if (
    context.name !== NATIVE_UNIT_PROGRAM.wrapper ||
    context.importer !== NATIVE_UNIT_PROGRAM.caller ||
    !nativeUnitProgramVerified(module, source, context)
  )
    return undefined;
  const binary = parameterKey(functionNamed(module, "spawnNativeCli"), 0);
  if (!binary) return undefined;
  context.onUnitBinding?.({
    ...NATIVE_UNIT_PROGRAM,
    proofKind: "reviewed-canonical-unit-source",
    artifactVerified: false,
    executions: [
      { kind: "unit-self-runtime-version", executable: "process.execPath", argv: ["--version"] },
      {
        kind: "unit-known-absent-temp-path",
        executable: "streamFixture().missingBinary",
        argv: [[], ["--version"]],
      },
      {
        kind: "unit-self-runtime-temp-environment",
        executable: "process.execPath",
        argv: ["-e", "childProgram"],
        temporaryDirectory: "tempRoots.entries().tempRoot",
      },
    ],
  });
  return binary;
}

function nativeBatchUnitRoute(
  module: Record<string, unknown>,
  source: string,
  context: SourceCodeContext,
): string | undefined {
  if (
    context.name !== NATIVE_UNIT_PROGRAM.wrapper ||
    context.importer !== NATIVE_BATCH_UNIT_CALLER.path ||
    !reviewedUnitSourceMatches(source, module, NATIVE_UNIT_PROGRAM, "wrapper")
  )
    return undefined;
  const caller = context.importerSource;
  if (
    caller === undefined ||
    caller !== context.read(NATIVE_BATCH_UNIT_CALLER.path) ||
    sourceDigest(caller) !== NATIVE_BATCH_UNIT_CALLER.sourceSha256
  )
    return undefined;
  let callerModule: Record<string, unknown>;
  try {
    callerModule = parseSync(caller, { syntax: "typescript", tsx: true }) as unknown as Record<
      string,
      unknown
    >;
  } catch {
    return undefined;
  }
  const spawn = importKey(callerModule, "./native-cli-process", "spawnNativeCli");
  const batch = importKey(callerModule, "./native-render-batch", "renderNativeFixtureBatch");
  const child = functionNamed(callerModule, "runChild");
  const childCalls = astNodes(child).filter(
    (node) => node.type === "CallExpression" && identifierKey(node.callee) === spawn,
  );
  const batchCalls = astNodes(callerModule).filter(
    (node) => node.type === "CallExpression" && identifierKey(node.callee) === batch,
  );
  const wrapper = functionNamed(module, "spawnNativeCli");
  const binary = parameterKey(wrapper, 0);
  return spawn && batch && child && childCalls.length === 1 && batchCalls.length === 3 && binary
    ? unchangedParameter(wrapper, binary)
      ? binary
      : undefined
    : undefined;
}

export { nativeBatchUnitRoute, nativeUnitRoute, reviewedUnitSourceMatches };
