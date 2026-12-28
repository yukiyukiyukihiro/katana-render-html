import { createHash } from "node:crypto";
import type { SourceCodeContext } from "./harness-graph-bindings";
import { moonStaticLeaf } from "./harness-graph-moon-order";
import type { MoonTask } from "./harness-graph-moon-types";
import type { ContractPolicy } from "./harness-graph-policy";
import { moonCommand } from "./harness-graph-runtime-profiles";
import { moonClosure } from "./harness-graph-runtime-tasks";
import { shellWords } from "./harness-graph-tokens";
import { object } from "./harness-graph-values";

function ciCommands(job: Record<string, unknown> | undefined): string[] {
  const steps = Array.isArray(job?.steps) ? job.steps : [];
  if (
    !job ||
    job["continue-on-error"] ||
    /always\(|failure\(|cancelled\(/.test(String(job.if ?? ""))
  )
    throw new Error("unsafe/missing CI job");
  return steps.flatMap((value) => {
    const step = object(value);
    if (typeof step?.run !== "string") return [];
    if (step["continue-on-error"] || /always\(|failure\(|cancelled\(/.test(String(step.if ?? ""))) {
      if (
        /^(?:just\s|bun run moon\s|moon\s|bun scripts\/html\/harness-contract-cli|cargo (?:build|test|run)\s)/m.test(
          step.run,
        ) ||
        step.run.includes("python3 scripts/hooks/full_check_admission.py ")
      )
        throw new Error("unsafe CI run step");
      return [];
    }
    return step.run
      .split("\n")
      .map((line) => line.trim())
      .filter(Boolean);
  });
}

const CI_ADMISSION_PREFLIGHT = "python3 scripts/hooks/full_check_admission.py --run-preflight";
const CI_ADMISSION_ENTRY = "python3 scripts/hooks/full_check_admission.py --run-source-static";

function ciStaticCommands(
  commands: string[],
  target: string,
  read: SourceCodeContext["read"],
): string[] {
  if (target !== "krr:source-static" || !commands.includes(CI_ADMISSION_ENTRY)) return commands;
  const source = read("scripts/hooks/full_check_admission.py");
  if (
    source === undefined ||
    createHash("sha256").update(source.replaceAll("\r\n", "\n")).digest("hex") !==
      "16bf232ff29f4c8bf5e4bc90fa733a9c9829581f4000808a35ec4c3e259481ff"
  )
    throw new Error("CI admission wrapper binding differs");
  const equivalent = new Map([
    [CI_ADMISSION_PREFLIGHT, "bun scripts/html/harness-contract-cli.ts"],
    [
      CI_ADMISSION_ENTRY,
      "bun run moon --concurrency 3 exec krr:source-static --on-failure continue --no-actions",
    ],
  ]);
  return commands.map((command) => equivalent.get(command) ?? command);
}

function conditionalCiStaticStep(value: unknown, target: string): boolean {
  const step = object(value);
  if (!step || step.if === undefined || typeof step.run !== "string") return false;
  const command = step.run.trim();
  return command.includes(target) || [CI_ADMISSION_ENTRY, CI_ADMISSION_PREFLIGHT].includes(command);
}

function ciStaticTasks(
  moon: NonNullable<ContractPolicy["moon"]>,
  job: Record<string, unknown> | undefined,
  commands: string[],
  tasks: Map<string, MoonTask>,
  read: SourceCodeContext["read"],
): Set<string> {
  const target = `${moon.project}:${moon.ciEntry ?? moon.entry}`;
  const staticCommands = ciStaticCommands(commands, target, read);
  const entryIndex = staticCommands.findIndex((command) =>
    moonCommand(shellWords(command), target),
  );
  if (entryIndex < 0) throw new Error("CI moon entry registration missing");
  const preflightIndex = staticCommands.indexOf("bun scripts/html/harness-contract-cli.ts");
  if (preflightIndex < 0 || preflightIndex >= entryIndex)
    throw new Error("CI contract preflight ordering missing");
  const upstreamSteps = job?.steps;
  if (
    Array.isArray(upstreamSteps) &&
    upstreamSteps.some((step) => conditionalCiStaticStep(step, target))
  )
    throw new Error("conditional CI static entry");
  const staticTasks = moonClosure(moon.ciEntry ?? moon.entry, tasks);
  for (const name of moon.ciRequiredStatic ?? []) {
    if (!staticTasks.has(name) || tasks.get(name)?.leaf !== moonStaticLeaf(name, moon))
      throw new Error(`CI static leaf missing: ${name}`);
  }
  return staticTasks;
}

function ciDownstreamLeaves(
  moon: NonNullable<ContractPolicy["moon"]>,
  downstream: Record<string, unknown> | undefined,
  recipes: Map<string, string>,
): string[] {
  const needs = typeof downstream?.needs === "string" ? [downstream.needs] : downstream?.needs;
  if (!Array.isArray(needs) || !needs.includes(moon.ciJob))
    throw new Error("CI required static job dependency missing");
  const downstreamCommands = ciCommands(downstream);
  const leaves = downstreamCommands.flatMap((command) => {
    const words = shellWords(command);
    return words[0] === "just" && recipes.has(words[1] ?? "") ? [words[1] ?? ""] : [];
  });
  const firstHeavy = downstreamCommands.findIndex((command) => {
    const words = shellWords(command);
    return (
      (words[0] === "just" &&
        (moon.requiredHeavy.includes(words[1] ?? "") ||
          /(?:test|coverage|fidelity|interaction|package-check)$/.test(words[1] ?? ""))) ||
      (words[0] === "cargo" && ["build", "test", "run"].includes(words[1] ?? ""))
    );
  });
  for (const name of moon.ciBeforeHeavy ?? []) {
    const index = downstreamCommands.indexOf(`just ${name}`);
    if (index < 0 || firstHeavy < 0 || index >= firstHeavy)
      throw new Error(`CI static ordering missing: ${name}`);
  }
  return leaves;
}

export { ciCommands, ciDownstreamLeaves, ciStaticTasks };
