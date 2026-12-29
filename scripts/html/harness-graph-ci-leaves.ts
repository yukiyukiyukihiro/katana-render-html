import { createHash } from "node:crypto";
import type { SourceCodeContext } from "./harness-graph-bindings";
import { ciCommands, ciDownstreamLeaves, ciStaticTasks } from "./harness-graph-ci-steps";
import type { MoonTask } from "./harness-graph-moon-types";
import type { ContractPolicy } from "./harness-graph-policy";
import { biomeBootstrapDispatchVerified, moonCommand } from "./harness-graph-runtime-profiles";
import { shellWords } from "./harness-graph-tokens";
import { object } from "./harness-graph-values";

function ciMoonLeaves(
  moon: NonNullable<ContractPolicy["moon"]>,
  workflow: Record<string, unknown>,
  tasks: Map<string, MoonTask>,
  recipes: Map<string, string>,
  fullLeaves: string[],
  bridgeRecipe: string,
  read: SourceCodeContext["read"],
): string[] {
  const jobs = object(workflow.jobs);
  const job = object(jobs?.[moon.ciJob]);
  const commands = ciCommands(job);
  if (!moon.downstreamJob) {
    const target = `${moon.project}:${moon.entry}`;
    if (
      commands.some((command) => moonCommand(shellWords(command), target)) ||
      commands.includes(`just ${bridgeRecipe}`)
    )
      return fullLeaves;
    throw new Error("CI moon entry registration missing");
  }
  const staticTasks = ciStaticTasks(moon, job, commands, tasks, read);
  const leaves = ciDownstreamLeaves(moon, object(jobs?.[moon.downstreamJob]), recipes);
  return [...leaves, ...[...staticTasks].flatMap((name) => tasks.get(name)?.leaf ?? [])];
}

// 実producer・consumerをreviewしたepochに固定し、呼出文字列だけの偽装を拒否する。
const MOON_TERMINAL_SOURCES = {
  "scripts/hooks/run_parallel_checks.py":
    "243154bf4192bb1e24f218fea13c53b43bc4a7c6a81c7220320a5d81c0152a90",
  "scripts/html/harness-contract-cli.ts":
    "1972643cca5c90164faec1d8848b842b75eaa899db8daedf809bb7cbc4374894",
  "scripts/html/harness-cli-action-reports.ts":
    "37ee562e406ceab1df0fea54b0f61d236bcc03a493863b34c3b339e207e55afd",
  "scripts/html/harness-cli-cached-artifacts.ts":
    "cdfa1dde7423937fe73116b2aa54603584e98631c6041c21634b337bd8854a94",
  "scripts/html/harness-cli-fingerprint.ts":
    "10870620c8d4710e1abaa39b8bb7f417d42077e0ddbbe087a6da21c282050fb6",
  "scripts/html/harness-cli-inventory.ts":
    "41430cd89e713d90b7591c553d8379c080efbd4a2921bc704d39930a8835539e",
  "scripts/html/harness-cli-native-coverage.ts":
    "2c778e4236ea5f7bc74cb00f5385f04bb76ff7b89a3161d8e027132e70c8d5e9",
  "scripts/html/harness-cli-report-shape.ts":
    "f3ea4a6387cbcb28aa0b2582d1ce5d8a3c4fe59e3ba76ccdb32e912e315d0758",
  "scripts/html/harness-cli-repository.ts":
    "0346dc42ec851589cb96f36aa2b5bd117f8caf4a20d83af648141ec51452d3cc",
  "scripts/html/harness-cli-run-contract.ts":
    "95ec5ae9ece89ae3cb0d45a83abb2b26f7b4a448f6f23a1632abea61ec2ba07b",
  "scripts/html/harness-cli-schema.ts":
    "142aca4b9ca859d31d5c7b96116491be196b87f01e29c66f619295de1ebcb5e9",
} as const;

function moonTerminalSourcesRegistered(
  policy: ContractPolicy,
  read: (name: string) => string | undefined,
  root: string,
): boolean {
  return (
    policy.localBridge.source === "scripts/hooks/run_parallel_checks.py" &&
    root.includes(policy.localBridge.source) &&
    Object.entries(MOON_TERMINAL_SOURCES).every(([name, digest]) => {
      const source = read(name);
      // checkout時のCRLFだけを正規化し、Windowsでも同じreview済み意味へ束縛する。
      return (
        source !== undefined &&
        createHash("sha256").update(source.replaceAll("\r\n", "\n")).digest("hex") === digest
      );
    })
  );
}

function localMoonRegistered(
  policy: ContractPolicy,
  read: (name: string) => string | undefined,
  bridge: string,
  root: string,
  errors: string[],
): boolean {
  const moon = policy.moon;
  if (!moon) throw new Error("moon policy missing");
  if (moon.project === "krr" && moon.entry === "coverage") {
    const registered = moonTerminalSourcesRegistered(policy, read, root);
    if (!registered) errors.push("local terminal report producer binding differs");
    return registered;
  }
  const quoted = [...bridge.matchAll(/["']([^"'\n]+)["']/g)].map((match) => match[1] ?? "");
  const start = quoted.findIndex(
    (word, index) => word === "bun" && quoted[index + 1] === "run" && quoted[index + 2] === "moon",
  );
  const words = quoted.slice(start, start + 9);
  if (words[3] === "--concurrency" && words[4] === "exec") words.splice(4, 0, "JOBS");
  const registered =
    root.includes(policy.localBridge.source) &&
    start >= 0 &&
    bridge.includes("str(jobs)") &&
    moonCommand(words, `${moon.project}:${moon.entry}`);
  if (!registered) errors.push("local moon bridge entry missing");
  if (
    moon.downstreamJob &&
    (!bridge.includes('"scripts/html/harness-contract-cli.ts"') ||
      !bridge.includes("if preflight.returncode != 0:") ||
      !bridge.includes("return preflight.returncode") ||
      bridge.indexOf('"scripts/html/harness-contract-cli.ts"') > bridge.indexOf('"moon"'))
  )
    errors.push("local contract preflight missing");
  return registered;
}

function moonBootstrapLeaves(
  moon: NonNullable<ContractPolicy["moon"]>,
  recipes: Map<string, string>,
  errors: string[],
): string[] {
  if (!moon.requiredStatic.includes("rust-facts-host-prebuild")) return [];
  if (biomeBootstrapDispatchVerified(recipes)) return ["biome"];
  errors.push("Biome bootstrap dispatch differs");
  return [];
}

export { ciMoonLeaves, localMoonRegistered, moonBootstrapLeaves };
