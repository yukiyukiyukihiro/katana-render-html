import { z } from "zod";
import type { MoonRunContract } from "./harness-cli-report-shape";
import { nativeCoverageCacheTask } from "./native-coverage-cache-contract";

function nativeCoverageProducerForTarget(
  contract: MoonRunContract,
  target: string,
): "root" | "performance" | undefined {
  const name =
    target === "krr:unit-test"
      ? "unit-test"
      : target === "krr:performance-coverage"
        ? "performance-coverage"
        : undefined;
  if (!name) return undefined;
  const expected = name === "unit-test" ? "root-test-and-coverage" : "performance-harness-coverage";
  const task = contract.tasks[name];
  if (!task || task.leaf !== expected || task.options.cache !== "local") return undefined;
  if (!nativeCoverageCacheTask(name, { command: ["just", expected] })) return undefined;
  const aggregate = contract.tasks.coverage;
  const root = contract.tasks["unit-test"];
  if (
    contract.entry !== "coverage" ||
    aggregate?.leaf !== "coverage-result-check" ||
    aggregate.options.cache !== false ||
    aggregate.deps.join("\0") !== "unit-test" ||
    root?.deps.join("\0") !== "performance-coverage"
  )
    return undefined;
  return name === "unit-test" ? "root" : "performance";
}

function validateNativeCoverageReceipt(root: string, producer: "root" | "performance"): void {
  const result = Bun.spawnSync(
    [
      "just",
      "--command",
      "python3",
      "scripts/release/native_coverage_result_cli.py",
      "--repo",
      root,
      "local-validate",
      "--producer",
      producer,
    ],
    { cwd: root, stdout: "pipe", stderr: "pipe" },
  );
  if (result.exitCode !== 0) {
    const stderr = result.stderr.toString("utf8").slice(-2048);
    throw new Error(
      `local native coverage receipt validation failed: ${producer}; actualExit=${result.exitCode}; stderr=${stderr}`,
    );
  }
  const receipt = z
    .strictObject({
      schema: z.literal("krr-native-local-coverage-receipt-v1"),
      valid: z.literal(true),
      cacheable: z.literal(true),
      producer: z.enum(["root", "performance"]),
    })
    .parse(JSON.parse(result.stdout.toString("utf8")));
  if (receipt.producer !== producer)
    throw new Error("local native coverage receipt producer differs");
}

export { nativeCoverageProducerForTarget, validateNativeCoverageReceipt };
