import { justRecipes } from "./harness-contract-graph";
import { classicJustfile } from "./harness-suite-fixture-classic";

const runtimeAssetRecipes = justRecipes(classicJustfile);

const assetCommands = [
  ...(runtimeAssetRecipes.get("runtime-asset-script-other-run") ?? "").split("\n"),
  ...(runtimeAssetRecipes.get("runtime-unused-script-regression-run") ?? "").split("\n"),
]
  .map((line) => line.trim())
  .filter(Boolean);

export { assetCommands };
