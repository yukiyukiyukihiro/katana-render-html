import fs from "node:fs";
import path from "node:path";

const probePath = "scripts/html/visual-state-fidelity.ts";

const productionImporter = "scripts/html/fidelity-acceptance-cli.ts";

const importerPaths = [
  productionImporter,
  "scripts/html/visual-state-fidelity_test.ts",
  "scripts/html/dynamic-fidelity_test.ts",
  "scripts/html/feature-catalog_test.ts",
];

const probeSource = fs.readFileSync(path.join(import.meta.dir, "visual-state-fidelity.ts"), "utf8");

const importerSources = new Map<string, string>(
  importerPaths.map((name): [string, string] => [
    name,
    fs.readFileSync(path.join(import.meta.dir, path.basename(name)), "utf8"),
  ]),
);

const read = (name: string) =>
  importerSources.get(name) ?? (name === probePath ? probeSource : undefined);

const probeContext = (importer?: string, importerSource?: string) => ({
  name: probePath,
  ...(importer === undefined ? {} : { importer }),
  ...(importerSource === undefined ? {} : { importerSource }),
  read,
});

export {
  importerPaths,
  importerSources,
  probeContext,
  probePath,
  probeSource,
  productionImporter,
  read,
};
