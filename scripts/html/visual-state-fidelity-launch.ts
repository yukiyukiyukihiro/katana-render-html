import fs from "node:fs";
import path from "node:path";
import { chromium } from "playwright";
import type { CatalogCaptureProducerContext } from "./catalog-capture-producer-context";
import type { loadFeatureCatalog } from "./feature-catalog";
import { sha256File } from "./reference-capture";
import type { CatalogStage90ConditionPlan } from "./stage-score-suite";
import { collectCatalogConditions } from "./visual-state-fidelity-collection";
import type {
  CatalogStage90ResumeOptions,
  ResolvedCatalogChromeExecutable,
} from "./visual-state-fidelity-font-request";
import {
  requireChromeRuntimeVersion,
  writeCatalogStage90ResumeReports,
} from "./visual-state-fidelity-identity";
import { readCatalogStage90Resume } from "./visual-state-fidelity-resume";
import type { CatalogStage90Capture } from "./visual-state-fidelity-selection";

export async function captureCatalogStage90WithBrowser(
  catalog: ReturnType<typeof loadFeatureCatalog>,
  plan: CatalogStage90ConditionPlan,
  binary: string,
  planPath: string,
  outputDirectory: string,
  binarySha256: string,
  producerContext: CatalogCaptureProducerContext,
  resume: CatalogStage90ResumeOptions | undefined,
  requestedChrome: ResolvedCatalogChromeExecutable | undefined,
): Promise<
  Pick<CatalogStage90Capture, "conditions" | "fontIdentityCaptures" | "chromeRuntimeVersion">
> {
  const server = requestedChrome
    ? await chromium.launchServer({ executablePath: requestedChrome.path, headless: true })
    : await chromium.launchServer({ channel: "chrome", headless: true });
  let browser: Awaited<ReturnType<typeof chromium.launch>> | undefined;
  try {
    const chromeIdentity = assertLaunchedChromeIdentity(server, requestedChrome);
    const connected = await chromium.connect(server.wsEndpoint());
    browser = connected;
    const chromeRuntimeVersion = requireChromeRuntimeVersion(connected);
    const prior = resume
      ? readCatalogStage90Resume(resume, planPath, {
          binaryPath: path.resolve(binary),
          chromeExecutablePath: chromeIdentity.path,
          chromeExecutableSha256: chromeIdentity.sha256,
          fontObserver: chromeIdentity.fontObserver === true,
          producerContext,
          chromeRuntimeVersion,
        })
      : undefined;
    writeCatalogStage90ResumeReports(outputDirectory, plan, prior);
    const captured = await collectCatalogConditions(
      connected,
      catalog,
      plan,
      binary,
      binarySha256,
      outputDirectory,
      chromeIdentity,
      prior,
    );
    return { ...captured, chromeRuntimeVersion };
  } finally {
    try {
      if (browser) await browser.close();
    } finally {
      await server.close();
    }
  }
}

function assertLaunchedChromeIdentity(
  server: Awaited<ReturnType<typeof chromium.launchServer>>,
  requestedChrome: ResolvedCatalogChromeExecutable | undefined,
): ResolvedCatalogChromeExecutable {
  const chromeProcess = server.process();
  if (!chromeProcess.spawnfile)
    throw new Error("Chrome server process did not expose its executable path");
  const pathValue = fs.realpathSync(chromeProcess.spawnfile);
  const sha256 = sha256File(pathValue);
  if (requestedChrome && (pathValue !== requestedChrome.path || sha256 !== requestedChrome.sha256))
    throw new Error("launched Chrome executable does not match the requested pin");
  return {
    path: pathValue,
    sha256,
    ...(requestedChrome?.fontObserver ? { fontObserver: true } : {}),
  };
}
