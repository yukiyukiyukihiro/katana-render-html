import { z } from "zod";
import { memoryPolicy, phases, referenceBuild, scope, sha256 } from "./performance-history-policy";

const record = z
  .strictObject({
    id: z.string().min(1),
    sourceCommit: z.string().regex(/^[a-f0-9]{40}$/),
    verificationCompletedAtUtc: z.iso.datetime(),
    bundleManifestSha256: sha256,
    referenceBuild: referenceBuild.optional(),
    scope,
    measuredAcceptance: z.strictObject({
      verifierRun: z.string().min(1),
      verifierExitCode: z.number().int(),
      performanceNonregression: z.boolean(),
      htmlMinimumScore: z.number().finite().min(0).max(100),
      htmlScoreThreshold: z.number().finite().min(0).max(100),
      outputFontIdentityEquivalence: z.enum(["established", "not-established"]),
    }),
    candidatePhaseStatistics: phases,
    memoryPolicy: memoryPolicy.optional(),
    evidence: z.strictObject({
      summaryRun: z.string().min(1),
      summarySha256: sha256,
      verifierStdoutSha256: sha256,
    }),
    reuseStatus: z.literal(
      "historical-result; current-source eligibility must be verified separately",
    ),
  })
  .refine(
    ({ scope: value }) =>
      value.candidateConditions === value.pairedConditions + value.candidateOnlyConditions &&
      value.candidateSamplesPerPhase ===
        value.candidateConditions * value.trialsPerConditionPerPhase &&
      value.candidateAndBaselineSamplesPerPhase ===
        (value.candidateConditions + value.pairedConditions) * value.trialsPerConditionPerPhase &&
      value.phaseRecords === value.candidateAndBaselineSamplesPerPhase * 6,
  )
  .superRefine((entry, context) => {
    if (entry.memoryPolicy) {
      if (entry.memoryPolicy.candidateConditions !== entry.scope.candidateConditions) {
        context.addIssue({
          code: "custom",
          path: ["memoryPolicy", "candidateConditions"],
          message: "memory policy condition count differs from scope",
        });
      }
      if (entry.memoryPolicy.acceptedConditions !== entry.memoryPolicy.candidateConditions) {
        context.addIssue({
          code: "custom",
          path: ["memoryPolicy", "acceptedConditions"],
          message: "memory policy must accept every recorded candidate condition",
        });
      }
      if (
        entry.memoryPolicy.version !== "html-memory-v2" &&
        (entry.memoryPolicy.candidateConditions !== 84 ||
          entry.memoryPolicy.acceptedConditions !== 84)
      ) {
        context.addIssue({
          code: "custom",
          path: ["memoryPolicy", "candidateConditions"],
          message: "memory policy must cover all 84 conditions",
        });
      }
      if (!entry.measuredAcceptance.performanceNonregression) {
        context.addIssue({
          code: "custom",
          path: ["measuredAcceptance", "performanceNonregression"],
          message: "memory policy evidence requires recorded performance nonregression",
        });
      }
    }
  });

export const performanceHistorySchema = z
  .strictObject({
    schema: z.union([
      z.literal("krr-html-performance-history-v1"),
      z.literal("krr-html-performance-history-v2"),
    ]),
    activeReferenceRecordId: z.string().min(1),
    activeReferenceSelectionNote: z.string().min(1),
    records: z.array(record).min(1),
  })
  .superRefine((history, context) => {
    const ids = new Set(history.records.map((entry) => entry.id));
    if (ids.size !== history.records.length) {
      context.addIssue({ code: "custom", message: "duplicate record id" });
    }
    if (history.schema === "krr-html-performance-history-v1") {
      history.records.forEach((entry, index) => {
        if (entry.memoryPolicy !== undefined) {
          context.addIssue({
            code: "custom",
            path: ["records", index, "memoryPolicy"],
            message: "v1 history cannot contain memory policy metadata",
          });
        }
      });
    }
  });

export type PerformanceHistory = z.infer<typeof performanceHistorySchema>;
export type PerformanceHistoryRecord = PerformanceHistory["records"][number];
