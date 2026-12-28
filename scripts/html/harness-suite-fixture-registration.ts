import fs from "node:fs";
import path from "node:path";
import { executionGraph, policyContract } from "./harness-contract-graph";

const root = path.resolve(import.meta.dir, "../..");

const justfile = fs.readFileSync(path.join(root, "Justfile"), "utf8");

const moonSource = fs.readFileSync(path.join(root, "moon.yml"), "utf8");

const policy = policyContract.parse(
  JSON.parse(fs.readFileSync(path.join(root, "scripts/html/harness-contract-policy.json"), "utf8")),
);

const graph = (moon: string, recipes = justfile, codeRoots = policy.codeRoots) =>
  executionGraph(
    { ...policy, codeRoots },
    (name) => {
      if (name === "moon.yml") return moon;
      if (name === "Justfile") return recipes;
      const file = path.join(root, name);
      return fs.existsSync(file) ? fs.readFileSync(file, "utf8") : undefined;
    },
    {},
    new Set(),
  );

const orderGraph = (moon: string) => graph(moon, justfile, []);

const currentErrors = graph(moonSource).errors;

const currentOrderErrors = currentErrors.filter((error) => error.includes("order bypass"));

export { currentErrors, currentOrderErrors, graph, justfile, moonSource, orderGraph };
