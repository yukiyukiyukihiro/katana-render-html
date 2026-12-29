import type { JsonValue } from "./dynamic-state";

export function inspectDynamicDomBoundary({ state }: { state: string; width: number }): JsonValue {
  if (state !== "expected-state") throw new Error(`Unknown dynamic DOM state: ${state}`);
  const removed = document.querySelector("#old");
  const item = document.querySelector<HTMLParagraphElement>("#root p.ready");
  if (
    removed ||
    !item ||
    item.textContent !== "追加" ||
    item.dataset.state !== "done" ||
    getComputedStyle(item).color !== "rgb(20, 80, 140)" ||
    !item.isConnected
  )
    throw new Error("Dynamic DOM mutation boundary missing");
  return {
    removed: true,
    text: item.textContent,
    state: item.dataset.state,
    color: getComputedStyle(item).color,
  };
}

export function inspectEventsBoundary({ state }: { state: string; width: number }): JsonValue {
  if (state !== "expected-state") throw new Error(`Unknown events state: ${state}`);
  const field = document.querySelector<HTMLInputElement>("#field");
  const result = document.querySelector("#result")?.textContent;
  const key = document.querySelector("#keyboard")?.textContent;
  const expected = "capture>bubble>input>capture>bubble>submit";
  if (field?.value !== "入力" || result !== expected || key !== "Shift")
    throw new Error("Real event delivery boundary missing");
  return { inputValue: field.value, eventOrder: result, key };
}

export function inspectAsyncBoundary({ state }: { state: string; width: number }): JsonValue {
  if (state !== "expected-state") throw new Error(`Unknown async state: ${state}`);
  const output = document.querySelector("#state")?.textContent ?? "";
  const microtask = output.indexOf("microtask");
  const ready = output.indexOf("ready");
  const timer = output.indexOf("timer");
  if (microtask < 0 || ready <= microtask || timer <= ready)
    throw new Error("Microtask, DOMContentLoaded, and timer order boundary missing");
  return { microtaskBeforeReady: true, readyBeforeTimer: true, output };
}

export function inspectObserversBoundary({ state }: { state: string; width: number }): JsonValue {
  if (state !== "expected-state") throw new Error(`Unknown observers state: ${state}`);
  const output = document.querySelector("#state")?.textContent ?? "";
  let callbacks: unknown;
  try {
    callbacks = JSON.parse(output);
  } catch {
    throw new Error("Observer callback log is not valid JSON");
  }
  const observed = document.querySelector("#observed");
  const bounds = observed?.getBoundingClientRect();
  if (
    !Array.isArray(callbacks) ||
    callbacks.join(",") !== "takeRecords,mutation,resize,intersection" ||
    !observed ||
    !bounds ||
    bounds.width <= 0 ||
    bounds.height <= 0
  )
    throw new Error("Mutation, resize, and intersection observer boundary missing");
  return { callbacks, observedWidth: bounds.width, observedHeight: bounds.height };
}

export function inspectResourcesBoundary({ state }: { state: string; width: number }): JsonValue {
  if (state !== "expected-state") throw new Error(`Unknown resources state: ${state}`);
  const image = document.querySelector<HTMLImageElement>("#pixel");
  const output = document.querySelector("#state")?.textContent;
  const fonts = document.documentElement.dataset.fonts;
  if (
    image?.complete !== true ||
    image.naturalWidth !== 1 ||
    image.naturalHeight !== 1 ||
    !image.currentSrc.startsWith("data:image/gif;base64,") ||
    output !== "loaded" ||
    fonts !== "ready" ||
    document.fonts.status !== "loaded"
  )
    throw new Error("Image resource and font-ready boundary missing");
  return { imageLoaded: true, naturalWidth: image.naturalWidth, fonts };
}
