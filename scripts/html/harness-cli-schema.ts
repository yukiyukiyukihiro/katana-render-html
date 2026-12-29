import { z } from "zod";
import { REVIEWED_MOON_VERSION } from "./harness-contract-graph";
import moonAuthorityInputs from "./moon-authority-inputs.json";

const sha256 = z.string().regex(/^[0-9a-f]{64}$/);
const moonAuthorityRegistry = z.strictObject({
  schema: z.literal(1),
  inputs: z
    .record(z.string().min(1), z.literal(true))
    .refine((inputs) => Object.keys(inputs).length > 0),
});
type MoonAuthorityName = keyof typeof moonAuthorityInputs.inputs;
const moonAuthorityNames = Object.keys(moonAuthorityInputs.inputs) as MoonAuthorityName[];
const inputSha256 = z.strictObject(
  Object.fromEntries(moonAuthorityNames.map((name) => [name, sha256])) as Record<
    MoonAuthorityName,
    typeof sha256
  >,
);
const fingerprintIdentity = z.strictObject({
  version: z.string().min(1),
  executableSha256: sha256,
});
const runtimeBundleToolFingerprint = z.strictObject({
  schema: z.literal("krr-runtime-bundle-tool-fingerprint-v1"),
  platform: z.string().min(1),
  arch: z.string().min(1),
  tools: z.strictObject({
    bun: fingerprintIdentity,
    just: fingerprintIdentity,
    node: fingerprintIdentity,
    bash: fingerprintIdentity,
    moon: z.strictObject({
      version: z.string().min(1),
      executableSha256: sha256,
      wrapperSha256: sha256,
      utilsSha256: sha256,
      packageSha256: sha256,
    }),
  }),
  environment: z.array(z.strictObject({ name: z.string().min(1), valueSha256: sha256 })),
});
const runtimeBundleFingerprintScript =
  "bun scripts/runtime-bundles/runtime-bundle-tool-fingerprint.ts";
const moonEntry = z.enum(["coverage", "runtime-bundle-check"]);
const nanoseconds = z.string().regex(/^(?:0|[1-9][0-9]*)$/);
const head = z.string().regex(/^(?:[0-9a-f]{40}|[0-9a-f]{64})$/);
const moonTask = z.strictObject({
  deps: z.array(z.string()).refine((deps) => new Set(deps).size === deps.length),
  leaf: z.string().nullable(),
  options: z.looseObject({
    cache: z.union([z.boolean(), z.literal("local")]),
    shell: z.literal(false),
    allowFailure: z.literal(false),
    expectFailure: z.literal(false),
    runInCI: z.literal("always"),
  }),
});
const runContract = z.strictObject({
  schema: z.literal(1),
  project: z.literal("krr"),
  entry: moonEntry,
  version: z.literal(REVIEWED_MOON_VERSION),
  inputSha256,
  tasks: z.record(z.string().min(1), moonTask),
});
const preflightContract = z.strictObject({
  schema: z.literal(1),
  staticContractOnly: z.literal(true),
  errors: z.array(z.string()).length(0),
  moonRunContract: runContract,
});
const verificationRequest = z.strictObject({
  schema: z.literal(1),
  entry: moonEntry.default("coverage"),
  preflightText: z.string(),
  reportText: z.string(),
  reportSha256: sha256,
  inputSha256Before: inputSha256,
  inputSha256After: inputSha256,
  headBefore: head,
  headAfter: head,
  startedNs: nanoseconds,
  finishedNs: nanoseconds,
  reportMtimeNs: nanoseconds,
});
const verificationSuccess = z.strictObject({
  schema: z.literal(1),
  status: z.literal("verified"),
  reportSha256: sha256,
  inputSha256,
  head,
  startedNs: nanoseconds,
  finishedNs: nanoseconds,
  reportMtimeNs: nanoseconds,
});

export {
  head,
  inputSha256,
  type MoonAuthorityName,
  moonAuthorityNames,
  moonAuthorityRegistry,
  moonEntry,
  moonTask,
  preflightContract,
  runContract,
  runtimeBundleFingerprintScript,
  runtimeBundleToolFingerprint,
  sha256,
  verificationRequest,
  verificationSuccess,
};
