import type {
  ContractPolicy,
  ExecutionGraph,
  ExternalToolResolver,
} from "./harness-contract-graph";
import { pythonRegistered, rustRegistered } from "./harness-scope-native";
import { shellRegistered } from "./harness-scope-shell";

export interface HarnessSnapshot {
  root: string;
  policy: ContractPolicy;
  graph: ExecutionGraph;
  codeFiles: string[];
  declaredCode: string[];
  tracked: Set<string>;
  biomeIncludes: string[];
  typeIncludes: string[];
  typeExcludes: string[];
  authorityFiles?: string[];
  javaScriptTyped?: (name: string) => boolean;
  externalToolResolver?: ExternalToolResolver;
  scopeMatches?: { biome: Record<string, number>; types: Record<string, number> };
  read: (name: string) => string | undefined;
}

function covered(file: string, includes: string[], excludes: string[] = []): boolean {
  return (
    includes.some((pattern) => !pattern.startsWith("!") && new Bun.Glob(pattern).match(file)) &&
    ![
      ...includes.filter((pattern) => pattern.startsWith("!")).map((pattern) => pattern.slice(1)),
      ...excludes,
    ].some((pattern) => new Bun.Glob(pattern).match(file))
  );
}

function staticScopeErrors(name: string, snapshot: HarnessSnapshot): string[] {
  const registeredErrors = registeredLanguageErrors(name, snapshot);
  if (registeredErrors !== undefined) return registeredErrors;
  if (!/\.[cm]?[jt]sx?$/.test(name))
    return [`required static checks unavailable for code language: ${name}`];
  const errors: string[] = [];
  if (!covered(name, snapshot.biomeIncludes)) errors.push(`lint scope missing: ${name}`);
  errors.push(...typedScopeErrors(name, snapshot));
  return errors;
}

function registeredLanguageErrors(name: string, snapshot: HarnessSnapshot): string[] | undefined {
  if (name.endsWith(".sh"))
    return shellRegistered(name, snapshot)
      ? []
      : [`Bash syntax and ShellCheck registration unavailable: ${name}`];
  if (name.endsWith(".py"))
    return pythonRegistered(name, snapshot)
      ? []
      : [`Python Ruff + strict type check registration unavailable: ${name}`];
  if (name.endsWith(".rs"))
    return rustRegistered(name, snapshot)
      ? []
      : [`Rust workspace/Clippy registration unavailable: ${name}`];
  return undefined;
}

function typedScopeErrors(name: string, snapshot: HarnessSnapshot): string[] {
  if (!/\.[cm]?jsx?$/.test(name))
    return covered(name, snapshot.typeIncludes, snapshot.typeExcludes)
      ? []
      : [`type scope missing: ${name}`];
  try {
    return snapshot.javaScriptTyped?.(name) === true ? [] : [`type scope missing: ${name}`];
  } catch (error) {
    return [`TypeScript project authority unavailable: ${name}: ${String(error)}`];
  }
}

export { staticScopeErrors };
