const invalidPolicyShapes: Array<[string, Record<string, unknown>]> = [
  ["dispatch array", { recipeDispatch: [] }],
  ["Python array", { python: [] }],
  ["Rust array", { rust: [] }],
  ["Moon null", { moon: null }],
  ["missing local recipes", { localRecipes: undefined }],
  ["missing bridge", { localBridge: undefined }],
  ["missing workflow", { ciWorkflow: undefined }],
  ["missing dispatch", { recipeDispatch: undefined }],
  ["missing roots", { codeRoots: undefined }],
  ["roots wrong type", { codeRoots: "scripts/" }],
  ["root member wrong type", { codeRoots: [1] }],
  ["schema mismatch", { schema: 2 }],
];

export { invalidPolicyShapes };
