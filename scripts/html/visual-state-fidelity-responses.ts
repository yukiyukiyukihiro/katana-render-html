import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import type { Page, Request, Response } from "playwright";
import type {
  ChromeResourceEntry,
  ChromeResourceRequest,
} from "./visual-state-fidelity-font-request";
import type { ChromeResourceProvenance } from "./visual-state-fidelity-resources";

export function mainFrameDocument(request: Request, page: Page): boolean | undefined {
  if (!request.isNavigationRequest()) return false;
  try {
    return request.frame() === page.mainFrame();
  } catch {
    return undefined;
  }
}

function resourceBodyDirectory(
  capturePath: string,
  conditionId: string,
  sourceSha256: string,
): string {
  const label = conditionId.replace(/[^a-zA-Z0-9.-]+/g, "_");
  return path.join(path.dirname(capturePath), `${label}-resources-${sourceSha256}`);
}

function responseIsBodySuccess(
  request: ChromeResourceRequest,
): request is ChromeResourceRequest & { response: Response } {
  return (
    request.finished &&
    !request.failed &&
    request.response !== undefined &&
    request.response.status() >= 200 &&
    request.response.status() < 300
  );
}

async function persistChromeResourceBody(
  request: ChromeResourceRequest & { response: Response },
  directory: string,
  index: number,
): Promise<ChromeResourceEntry | undefined> {
  let body: Buffer;
  try {
    body = await request.response.body();
  } catch {
    return undefined;
  }
  const bytesSha256 = createHash("sha256").update(body).digest("hex");
  const bodyPath = path.join(directory, `${String(index).padStart(4, "0")}-${bytesSha256}.body`);
  fs.writeFileSync(bodyPath, body, { flag: "wx" });
  return { url: request.url, bodyPath, bytesSha256, loaded: true };
}

export async function collectChromeResourceBodies(input: {
  requests: ChromeResourceRequest[];
  resourceUrls: string[];
  capturePath: string;
  conditionId: string;
  sourceSha256: string;
  unresolved: boolean;
}): Promise<ChromeResourceProvenance> {
  const output = resourceBodyDirectory(input.capturePath, input.conditionId, input.sourceSha256);
  const requests: ChromeResourceEntry[] = [];
  let inventoryComplete = !input.unresolved;
  let outputPrepared = false;
  for (const request of input.requests) {
    if (request.mainDocument) continue;
    if (!responseIsBodySuccess(request)) {
      inventoryComplete = false;
      continue;
    }
    if (!outputPrepared) {
      fs.mkdirSync(output, { recursive: false });
      outputPrepared = true;
    }
    const saved = await persistChromeResourceBody(request, output, requests.length);
    if (!saved) inventoryComplete = false;
    else requests.push(saved);
  }
  if (input.resourceUrls.some((url) => !requests.some((request) => request.url === url)))
    inventoryComplete = false;
  return { inventoryComplete, requests };
}
