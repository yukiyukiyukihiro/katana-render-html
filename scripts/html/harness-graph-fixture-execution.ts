import { astNodes } from "./harness-graph-ast";
import type {
  ExternalToolBinding,
  ExternalToolRequest,
  SourceCodeContext,
} from "./harness-graph-bindings";
import { DUPLICATION_CLI_FIXTURE } from "./harness-graph-fixtures";
import { type ProcessBinding, processMethod } from "./harness-graph-process-bindings";
import { canonicalNativeUnitAstDigest, sourceDigest } from "./harness-graph-programs";
import { functionNamed } from "./harness-graph-syntax";
import { object } from "./harness-graph-values";

function duplicationFixtureExecutions(
  module: Record<string, unknown>,
  context: SourceCodeContext | undefined,
): { calls: Map<Record<string, unknown>, string[]>; errors: string[] } {
  const result = new Map<Record<string, unknown>, string[]>();
  if (context?.name !== DUPLICATION_CLI_FIXTURE.caller) return { calls: result, errors: [] };
  if (DUPLICATION_CLI_FIXTURE.sources.some((source) => context.read(source) === undefined))
    return { calls: result, errors: ["!unresolved-executable"] };
  const fixture = functionNamed(module, "withDuplicationCliFixture");
  const runner = functionNamed(module, "runDuplicationCli");
  if (
    !fixture ||
    !runner ||
    canonicalNativeUnitAstDigest(module) !== DUPLICATION_CLI_FIXTURE.moduleAstSha256
  )
    return { calls: result, errors: ["!unresolved-executable"] };
  const calls = astNodes(runner).filter((node) => {
    const callee = object(node.callee);
    return (
      node.type === "CallExpression" &&
      callee?.type === "MemberExpression" &&
      object(callee.object)?.value === "Bun" &&
      object(callee.property)?.value === "spawnSync"
    );
  });
  if (calls.length === 1 && calls[0]) result.set(calls[0], ["!execute-local:duplication-check.ts"]);
  return {
    calls: result,
    errors: result.size === 1 ? [] : ["!unresolved-executable"],
  };
}

// このCLIは指定binaryをdrawio rasterizeに限って起動する。未検証binaryの実行証明ではない。
function drawioCandidateExecutions(
  module: Record<string, unknown>,
  source: string,
  context: SourceCodeContext | undefined,
  processes: Map<string, ProcessBinding>,
): Map<Record<string, unknown>, string[]> {
  const result = new Map<Record<string, unknown>, string[]>();
  if (
    context?.name !== "scripts/drawio/candidate-svg-rasterize.ts" ||
    sourceDigest(source) !== "1f5656e1851acaeb54e000943ea2895e5f70873362aa3cedb782f49f07ee86f3"
  )
    return result;
  const entrypoint = "crates/katana-render-runtime-cli/src/main.rs";
  const producer = "crates/katana-render-runtime-cli/src/diagram_cmd.rs";
  const entrypointSource = context.read(entrypoint);
  const producerSource = context.read(producer);
  if (
    entrypointSource === undefined ||
    producerSource === undefined ||
    sourceDigest(entrypointSource) !==
      "2912ee3ce781f3f562d10c3a8988741b0d10c57fa259aee8bb7eae3e9e0c5a17" ||
    sourceDigest(producerSource) !==
      "7ae6af316a170f7a58b1b59f22155e1463d00c6d88b21f5d7b2a461be8ae3caa"
  )
    return result;
  const calls = astNodes(module).filter((node) => {
    if (node.type !== "CallExpression") return false;
    const process = processMethod(object(node.callee), processes);
    return process?.api === "node" && process.method === "spawnSync";
  });
  if (calls.length === 1 && calls[0]) result.set(calls[0], [entrypoint]);
  return result;
}

export function externalToolBindingMatches(
  request: ExternalToolRequest,
  binding: ExternalToolBinding,
): boolean {
  return (
    Object.entries(request).every(([key, value]) => Reflect.get(binding, key) === value) &&
    binding.packageName === "typescript" &&
    binding.packageVersion === "7.0.2" &&
    binding.verification === "observed-local-pins" &&
    binding.artifactVerified === false &&
    binding.inputPins.length > 0 &&
    binding.inputPins.every(
      (pin) => pin.physicalPath.length > 0 && /^[a-f0-9]{64}$/.test(pin.sha256),
    ) &&
    binding.runtime.kind === "bun" &&
    binding.runtime.version === "1.4.5" &&
    binding.runtime.path.length > 0 &&
    /^[a-f0-9]{64}$/.test(binding.runtime.sha256) &&
    binding.lockIdentities.length > 0 &&
    binding.lockIdentities.every(
      (identity) => identity.defaultRegistry && identity.integrity.startsWith("sha512-"),
    )
  );
}

export { drawioCandidateExecutions, duplicationFixtureExecutions };
