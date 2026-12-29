import { isBuiltin } from "node:module";
import path from "node:path";
import type { ManagedCodeResolver } from "./harness-graph-bindings";
import type { ContractPolicy } from "./harness-graph-policy";
import { isCode } from "./harness-graph-values";

export function justRecipes(source: string): Map<string, string> {
  const result = new Map<string, string>();
  let current = "";
  for (const line of source.split("\n")) {
    const header = /^([\w-]+)(?:\s+[^:]*)?:(?![=])\s*(.*)$/.exec(line);
    if (header?.[1]) {
      current = header[1];
      result.set(current, header[2] ? `just ${header[2]}` : "");
    } else if (/^\s+\S/.test(line) && current)
      result.set(current, `${result.get(current)}\n${line}`);
    else if (/^\S/.test(line) && !line.startsWith("#")) current = "";
  }
  return result;
}

function resolvedImport(
  name: string,
  importer: string | undefined,
  resolveCode: ManagedCodeResolver,
  errors: string[],
): string | undefined {
  try {
    const target = resolveCode(name, importer);
    if (!isCode(target) || target.startsWith("../") || path.posix.isAbsolute(target))
      throw new Error("resolved source is not repository-relative managed code");
    return target;
  } catch (error) {
    errors.push(
      `code resolution failed: ${name}: ${error instanceof Error ? error.message : String(error)}`,
    );
    return undefined;
  }
}

function dependencyOrDataImport(name: string, dependencies: Set<string>): boolean {
  const packageName = name.startsWith("@")
    ? name.split("/").slice(0, 2).join("/")
    : name.split("/")[0];
  return (
    name === "bun" ||
    isBuiltin(name) ||
    dependencies.has(packageName ?? "") ||
    /\.(json|png|svg|html)$/.test(name)
  );
}

function sourceTarget(
  name: string,
  importer: string | undefined,
  dependencies: Set<string>,
  errors: string[],
  resolveCode?: ManagedCodeResolver,
): string | undefined {
  const childImport = name.startsWith("!child-import:");
  const childPathError = childImportPathError(name);
  if (childPathError) {
    errors.push(childPathError);
    return undefined;
  }
  if (childImport) name = name.slice("!child-import:".length);
  const marker = /^!execute(?:-local)?:/.exec(name)?.[0];
  const execution = marker !== undefined;
  if (marker) name = name.slice(marker.length);
  if (!execution && name.startsWith("#") && resolveCode)
    return resolvedImport(name, importer, resolveCode, errors);
  if (!execution && dependencyOrDataImport(name, dependencies)) return undefined;
  if (!execution && !isCode(name) && !name.startsWith(".") && !name.startsWith("!")) {
    errors.push(`unknown code dependency: ${name}`);
    return undefined;
  }
  const target = path.posix.normalize(
    importer ? path.posix.join(path.posix.dirname(importer), name) : name.replace(/^\.\//, ""),
  );
  if (target.startsWith("../") || path.posix.isAbsolute(target) || target.startsWith("!")) {
    errors.push(`unresolved/external code: ${name}`);
    return undefined;
  }
  return execution || isCode(target) ? target : `${target}.ts`;
}

function childImportPathError(name: string): string | undefined {
  if (!name.startsWith("!child-import:")) return undefined;
  const pathName = name.slice("!child-import:".length);
  return pathName.startsWith(".") ||
    path.posix.isAbsolute(pathName) ||
    path.win32.isAbsolute(pathName)
    ? `unresolved/external code: child eval path ${pathName}`
    : undefined;
}

function dispatchedRecipes(
  name: string,
  body: string,
  policy: ContractPolicy,
  read: (name: string) => string | undefined,
  errors: string[],
): string[] {
  const dispatch = policy.recipeDispatch[name];
  if (!dispatch) return [];
  const selector = read(dispatch.source) ?? "";
  if (!body.includes(dispatch.source)) errors.push(`missing recipe dispatcher: ${name}`);
  return dispatch.recipes.filter((selected) => {
    if (selector.includes(`"${selected}"`)) return true;
    errors.push(`missing dispatched recipe: ${selected}`);
    return false;
  });
}

export { dispatchedRecipes, sourceTarget };
