import { justRecipes, shellWords } from "./harness-contract-graph";
import { recipeRegistered, shellRegistered } from "./harness-scope-shell";
import type { HarnessSnapshot } from "./harness-scope-validation";

function pythonRegistered(name: string, snapshot: HarnessSnapshot): boolean {
  const policy = snapshot.policy.python;
  if (!policy || !name.startsWith("scripts/")) return false;
  const justfile = snapshot.read("Justfile") ?? "";
  const requiredRuntimePins = [
    'HTML_PERFORMANCE_SCIPY_VERSION := "1.18.1"',
    'HTML_PERFORMANCE_SCIPY_ENV := "KRR_HTML_PERFORMANCE_SCIPY_VERSION=" + HTML_PERFORMANCE_SCIPY_VERSION',
    'HTML_PERFORMANCE_TYPING_PATH := "scripts/release/typings"',
    'HTML_PERFORMANCE_PYTHON_REQUIREMENTS := REPO_ROOT + "/scripts/release/html-performance-requirements.lock"',
  ];
  const definitions = new Set(justfile.split(/\r?\n/).map((line) => line.trim()));
  if (!requiredRuntimePins.every((pin) => definitions.has(pin))) return false;
  const recipes = justRecipes(justfile);
  const lint = shellWords(recipes.get(policy.lintRecipe) ?? "");
  const types = shellWords(recipes.get(policy.typeRecipe) ?? "");
  const lintCommand = [
    "uvx",
    "--from",
    `ruff==${policy.ruff}`,
    "ruff",
    "check",
    "--select",
    "F,E4,E7,E9,B,UP",
    "scripts",
  ];
  const typeCommand = [
    "MYPYPATH={{HTML_PERFORMANCE_TYPING_PATH}}",
    "{{HTML_PERFORMANCE_SCIPY_ENV}}",
    "uvx",
    "--with-requirements",
    "{{quote(HTML_PERFORMANCE_PYTHON_REQUIREMENTS)}}",
    "--from",
    `mypy==${policy.mypy}`,
    "mypy",
    "--strict",
    "scripts",
  ];
  return (
    lint.join("\0") === lintCommand.join("\0") &&
    types.join("\0") === typeCommand.join("\0") &&
    recipeRegistered(policy.lintRecipe, snapshot) &&
    recipeRegistered(policy.typeRecipe, snapshot)
  );
}

function rustRegistered(name: string, snapshot: HarnessSnapshot): boolean {
  const policy = snapshot.policy.rust;
  if (!policy || !recipeRegistered(policy.lintRecipe, snapshot)) return false;
  const workspace = Bun.TOML.parse(snapshot.read(policy.workspace) ?? "") as Record<
    string,
    unknown
  >;
  const value = workspace.workspace as { members?: unknown; exclude?: unknown } | undefined;
  const members = Array.isArray(value?.members) ? value.members : [];
  const excludes = Array.isArray(value?.exclude) ? value.exclude : [];
  if (
    excludes.some(
      (pattern) => typeof pattern === "string" && new Bun.Glob(`${pattern}/**`).match(name),
    )
  )
    return false;
  const member = members.find(
    (entry) =>
      typeof entry === "string" && name.startsWith(`${entry}/`) && !name.includes("/target/"),
  );
  if (typeof member !== "string") return false;
  const manifest = Bun.TOML.parse(snapshot.read(`${member}/Cargo.toml`) ?? "") as Record<
    string,
    unknown
  >;
  if (!manifest.package) return false;
  if (!rustTarget(name, member, manifest) || snapshot.read(name) === undefined) return false;
  const lint = shellWords(
    justRecipes(snapshot.read("Justfile") ?? "").get(policy.lintRecipe) ?? "",
  );
  return (
    ["clippy", "--workspace", "--all-targets", "--all-features"].every((word) =>
      lint.includes(word),
    ) &&
    lint.some((word, index) => word === "-D" && lint[index + 1] === "warnings") &&
    !lint.some((word) => ["--exclude", "--no-default-features"].includes(word))
  );
}

function rustTarget(name: string, member: string, manifest: Record<string, unknown>): boolean {
  const packageOptions = manifest.package as Record<string, unknown>;
  const library = manifest.lib as Record<string, unknown> | undefined;
  if (
    (library || packageOptions.autolib !== false) &&
    name === `${member}/${library?.path ?? "src/lib.rs"}`
  )
    return true;
  if (packageOptions.autobins !== false && name === `${member}/src/main.rs`) return true;
  return [
    ["bin", "src/bin"],
    ["test", "tests"],
    ["bench", "benches"],
    ["example", "examples"],
  ].some(([kind, directory]) => {
    const automatic =
      packageOptions[kind === "bin" ? "autobins" : `auto${directory}`] !== false &&
      new Bun.Glob(`${member}/${directory}/*.rs`).match(name);
    const targets = manifest[kind ?? ""];
    return (
      automatic ||
      (Array.isArray(targets) &&
        targets.some((target) => target.path && name === `${member}/${target.path}`))
    );
  });
}

function languageRegistered(name: string, snapshot: HarnessSnapshot): boolean {
  if (name.endsWith(".sh")) return shellRegistered(name, snapshot);
  if (name.endsWith(".py")) return pythonRegistered(name, snapshot);
  return name.endsWith(".rs") && rustRegistered(name, snapshot);
}

export { languageRegistered, pythonRegistered, rustRegistered };
