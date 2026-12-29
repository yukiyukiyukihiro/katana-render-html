import { expect } from "bun:test";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { sha256File } from "./reference-capture";

export const CORETEXT_TEST_AXIS_ID = 2_003_265_652;

export const CORETEXT_TEST_AXIS_MINIMUM = 100;

export const CORETEXT_TEST_AXIS_MAXIMUM = 900;

export const CORETEXT_TEST_AXIS_DEFAULT = 400;

export const CORETEXT_TEST_AXIS_OUT_OF_RANGE = 901;

export const CORETEXT_TEST_U32_OVERFLOW = 4_294_967_296;

export const SOURCE_COMMENT = "\n<!-- html-pair-input-review-marker -->\n";

export function runCatalogPlanCli(
  output?: string,
  extraArgument?: string,
): ReturnType<typeof Bun.spawnSync> {
  if (output === undefined)
    return Bun.spawnSync([
      "bun",
      "scripts/html/fidelity-acceptance-cli.ts",
      "catalog-stage90-plan",
    ]);
  if (extraArgument !== undefined)
    return Bun.spawnSync([
      "bun",
      "scripts/html/fidelity-acceptance-cli.ts",
      "catalog-stage90-plan",
      output,
      extraArgument,
    ]);
  return Bun.spawnSync([
    "bun",
    "scripts/html/fidelity-acceptance-cli.ts",
    "catalog-stage90-plan",
    output,
  ]);
}

export function expectCatalogPlanArgumentsRejected(output: string): void {
  expect(runCatalogPlanCli().exitCode).not.toBe(0);
  expect(runCatalogPlanCli("").exitCode).not.toBe(0);
  expect(runCatalogPlanCli(output, "unexpected").exitCode).not.toBe(0);
}

export function expectPhysicalCatalogPlan(output: string): void {
  const plan = JSON.parse(fs.readFileSync(output, "utf8")) as {
    acceptance?: unknown;
    conditions?: unknown;
  };
  expect(plan.acceptance).toBe(false);
  if (!Array.isArray(plan.conditions)) throw new Error("CLI plan lacks conditions");
  const conditions = plan.conditions as {
    conditionId: string;
    fixturePath: string;
    sourceSha256: string;
  }[];
  expect(conditions).toHaveLength(84);
  expect(new Set(conditions.map(({ conditionId }) => conditionId)).size).toBe(84);
  for (const condition of conditions)
    expect(sha256File(condition.fixturePath)).toBe(condition.sourceSha256);
}

export function expectCatalogPlanCollisionPreservesBytes(output: string): void {
  fs.writeFileSync(output, "preserve existing output");
  expect(runCatalogPlanCli(output).exitCode).not.toBe(0);
  expect(fs.readFileSync(output, "utf8")).toBe("preserve existing output");
}

export async function withDynamicFixture(
  action: (fixture: string, directory: string) => void | Promise<void>,
): Promise<void> {
  const directory = fs.mkdtempSync(path.join(os.tmpdir(), "dynamic-paired-input-"));
  const fixture = path.join(directory, "fixture.html");
  fs.copyFileSync("tests/fixtures/html/aspects/script-dynamic-dom.html", fixture);
  try {
    await action(fixture, directory);
  } finally {
    fs.rmSync(directory, { recursive: true, force: true });
  }
}
