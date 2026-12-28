import { z } from "zod";

const strings = z.array(z.string());
export const policyContract = z.object({
  schema: z.literal(1),
  codeRoots: strings,
  localRecipes: strings,
  localBridge: z.object({ recipe: z.string(), source: z.string() }),
  ciWorkflow: z.string(),
  recipeDispatch: z.record(z.string(), z.object({ source: z.string(), recipes: strings })),
  python: z
    .object({ lintRecipe: z.string(), typeRecipe: z.string(), ruff: z.string(), mypy: z.string() })
    .optional(),
  rust: z.object({ lintRecipe: z.string(), workspace: z.string() }).optional(),
  moon: z
    .object({
      workspace: z.string(),
      config: z.string(),
      project: z.string(),
      entry: z.string(),
      barrier: z.string(),
      ciJob: z.string(),
      requiredStatic: strings,
      requiredHeavy: strings,
      ciEntry: z.string().optional(),
      downstreamJob: z.string().optional(),
      ciRequiredStatic: strings.optional(),
      ciBeforeHeavy: strings.optional(),
    })
    .optional(),
});

export type ContractPolicy = z.infer<typeof policyContract>;
