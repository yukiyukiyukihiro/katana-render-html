import { createHash } from "node:crypto";
import fs from "node:fs";
import type { FontReconciliationRejectionStage } from "./catalog-stage90-rejection-diagnostics";
import { parseChromeObserverFontFaces } from "./chromium-observer-font-pins";
import type { JsonValue } from "./dynamic-state";
import {
  jsonRecord,
  jsonResourceFiles,
  jsonSelectedFonts,
} from "./visual-state-fidelity-font-observation";
import {
  type ChromeFontIdentityCapture,
  type ChromeFontIdentityRequest,
  createChromeFontIdentityRequest,
} from "./visual-state-fidelity-font-request";
import {
  absolutePath,
  jsonArray,
  jsonNumber,
  jsonText,
  resourceBodiesStillMatch,
  sameJson,
  stringArray,
} from "./visual-state-fidelity-values";

export interface ChromeFontIdentityResponseCapture {
  conditionId: string;
  status: string;
  fontProvenance: JsonValue[];
  unknownReasons: string[];
}

interface ChromeFontIdentityResponse {
  inventoryMethod: string;
  inventoryLimit: string;
  captures: ChromeFontIdentityResponseCapture[];
}

export function readVerifiedFontRequest(
  reference: Record<string, JsonValue>,
  expectedConditionIds: readonly string[],
): ChromeFontIdentityRequest {
  const requestPath = absolutePath(reference.path, "font request path");
  const bytes = fs.readFileSync(requestPath);
  if (
    createHash("sha256").update(bytes).digest("hex") !==
      jsonText(reference.sha256, "request SHA") ||
    bytes.length !== jsonNumber(reference.sizeBytes, "request size")
  )
    throw new Error("Chrome font identity request bytes differ from the capture manifest");
  const value = jsonRecord(
    JSON.parse(bytes.toString("utf8")) as JsonValue,
    "font identity request",
  );
  if (value.schema !== "krr-chrome-font-identity-request-v1")
    throw new Error("Chrome font identity request schema is invalid");
  const captures = jsonArray(value.captures, "font identity request captures").map((capture) => {
    const row = jsonRecord(capture, "font identity request capture");
    const observerFaces = parseChromeObserverFontFaces(row.observerFaces);
    return {
      conditionId: jsonText(row.conditionId, "request condition id"),
      selectedFonts: jsonSelectedFonts(row.selectedFonts),
      resourceFiles: jsonResourceFiles(row.resourceFiles),
      ...(observerFaces.length > 0 && { observerFaces }),
    };
  });
  return createChromeFontIdentityRequest(captures, expectedConditionIds);
}

export function verifyFontIdentityResponse(
  value: JsonValue,
  responseSha256: string,
  requestRef: Record<string, JsonValue>,
  expectedConditionIds: readonly string[],
): ChromeFontIdentityResponse {
  const response = jsonRecord(value, "font identity response");
  if (
    response.schema !== "krr-chrome-font-identity-response-v1" ||
    response.requestSha256 !== requestRef.sha256 ||
    !/^[a-f0-9]{64}$/.test(responseSha256)
  )
    throw new Error("Chrome font identity response does not match its request");
  const inventoryMethod = jsonText(response.inventoryMethod, "font inventory method");
  const inventoryLimit = jsonText(response.inventoryLimit, "font inventory limit");
  const captures = jsonArray(response.captures, "font identity response captures").map(
    (capture) => {
      const row = jsonRecord(capture, "font identity response capture");
      if (!Array.isArray(row.fontProvenance))
        throw new Error("Chrome font identity response provenance is invalid");
      const unknownReasons = jsonArray(row.unknownReasons, "font identity unknown reasons");
      if (!unknownReasons.every((reason) => typeof reason === "string"))
        throw new Error("Chrome font identity unknown reason is invalid");
      return {
        conditionId: jsonText(row.conditionId, "response condition id"),
        status: jsonText(row.status, "response condition status"),
        fontProvenance: row.fontProvenance,
        unknownReasons: unknownReasons as string[],
      };
    },
  );
  if (
    captures.length !== expectedConditionIds.length ||
    captures.some((capture, index) => capture.conditionId !== expectedConditionIds[index])
  )
    throw new Error("Chrome font identity response condition coverage differs from the plan");
  return { inventoryMethod, inventoryLimit, captures };
}

export function preflightFontIdentityCondition(
  row: Record<string, JsonValue>,
  conditionId: string,
  request: ChromeFontIdentityCapture,
  result: ChromeFontIdentityResponseCapture,
  requestRef: Record<string, JsonValue>,
) {
  const observation = jsonRecord(row.fontIdentityObservation, "font identity observation");
  const reasons = [
    ...stringArray(observation.unknownReasons, "CDP unknown reasons"),
    ...result.unknownReasons,
  ];
  const resourceProvenance = jsonRecord(row.resourceProvenance, "resource provenance");
  const observedResources = jsonResourceFiles(resourceProvenance.requests);
  const observedFonts = jsonSelectedFonts(observation.selectedFonts);
  let preflightRejection: FontReconciliationRejectionStage | undefined;
  if (
    result.conditionId !== conditionId ||
    row.fontIdentityRequestConditionId !== conditionId ||
    row.fontIdentityRequestPath !== requestRef.path ||
    row.fontIdentityRequestSha256 !== requestRef.sha256 ||
    row.fontIdentityRequestSizeBytes !== requestRef.sizeBytes
  )
    preflightRejection = "font-reconciliation-request-binding";
  else if (
    !sameJson(observedResources, request.resourceFiles) ||
    resourceProvenance.inventoryComplete !== true
  )
    preflightRejection = "font-reconciliation-resource-inventory";
  else if (
    !sameJson(
      observedFonts.map((font) => ({ ...font })) as unknown as JsonValue,
      request.selectedFonts.map((font) => ({ ...font })) as unknown as JsonValue,
    ) ||
    !sameJson(
      parseChromeObserverFontFaces(row.observerFaces) as unknown as JsonValue,
      (request.observerFaces ?? []) as unknown as JsonValue,
    ) ||
    observation.status !== "observed"
  )
    preflightRejection = "font-reconciliation-selected-fonts";
  else if (result.status !== "resolved")
    preflightRejection = "font-reconciliation-probe-unresolved";
  else if (
    reasons.length > 0 ||
    result.fontProvenance.length === 0 ||
    result.fontProvenance.length !== request.selectedFonts.length
  )
    preflightRejection = "font-reconciliation-probe-result";
  else if (!resourceBodiesStillMatch(request.resourceFiles))
    preflightRejection = "font-reconciliation-resource-digest";
  return { preflightRejection, resourceProvenance, reasons };
}
