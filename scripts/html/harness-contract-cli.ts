import fs from "node:fs";
import type { z } from "zod";
import { verifyMoonRun } from "./harness-cli-fingerprint";
import { readJson, repositorySnapshot } from "./harness-cli-inventory";
import { moonRunContract } from "./harness-cli-run-contract";
import type { moonEntry } from "./harness-cli-schema";
import { checkHarnessContract, declaredValidationCode } from "./harness-contract";

export {
  validateRuntimeBundleCacheArray,
  validateRuntimeBundleCacheBlob,
} from "./harness-cli-cached-artifacts";
export { verifyMoonRun } from "./harness-cli-fingerprint";
export { repositorySnapshot, resolveRepositoryCode } from "./harness-cli-inventory";
export { moonRunContract, runtimeBundleCacheActionAuthorized } from "./harness-cli-run-contract";

if (import.meta.main) {
  const root = fs.realpathSync(process.cwd());
  if (process.argv[2] === "--verify-moon-run") {
    if (process.argv.length !== 3) throw new Error("unexpected Moon verification arguments");
    const request: unknown = JSON.parse(await Bun.stdin.text());
    console.log(JSON.stringify(verifyMoonRun(root, request)));
    process.exit(0);
  }
  const declared: string[] = [];
  let entry: z.infer<typeof moonEntry> = "coverage";
  for (let index = 2; index < process.argv.length; index += 2) {
    const flag = process.argv[index];
    const value = process.argv[index + 1];
    if (!value) throw new Error(`missing value for ${flag}`);
    if (flag === "--validation-config")
      declared.push(...declaredValidationCode(readJson(root, value)));
    else if (flag === "--moon-entry" && value === "runtime-bundle-check") entry = value;
    else if (flag === "--code-path") declared.push(value);
    else throw new Error(`unknown option: ${flag}`);
  }
  const errors = checkHarnessContract(repositorySnapshot(root, declared));
  console.log(
    JSON.stringify(
      {
        schema: 1,
        staticContractOnly: true,
        errors,
        moonRunContract: moonRunContract(root, entry),
      },
      null,
      2,
    ),
  );
  if (errors.length) process.exitCode = 1;
}
