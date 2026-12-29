/** @typedef {import("./dom_bootstrap_test-source.js").LoadElement} LoadElement */
/** @typedef {import("./dom_bootstrap_test-source.js").LoadHandler} LoadHandler */
/** @typedef {import("./dom_bootstrap_test-source.js").IntersectionRectFixture} IntersectionRectFixture */
/** @typedef {import("./dom_bootstrap_test-source.js").ClipMetadataFixture} ClipMetadataFixture */

import { expect } from "bun:test";
import {
  bodyLoadHandler,
  intersectionImplementation,
  staticBodyLoadHandler,
} from "./dom_bootstrap_test-source.js";

/** @param {ClipMetadataFixture} clip @param {IntersectionRectFixture} targetRect */
export const installIntersectionHarness = (
  clip,
  targetRect = { x: 0, y: 0, width: 100, height: 100 },
) => {
  /** @param {string} operation @param {string} nodeId */
  const nativeDom = (operation, nodeId) => {
    if (operation === "layoutMetrics")
      return JSON.stringify({ width: 100, height: 100, scrollX: 0, scrollY: 0 });
    if (operation === "layoutBoxPresent") return "1";
    if (operation === "intersectionMetadata")
      return JSON.stringify({
        clips: [clip],
        fragments: [],
        positioningOrigin: String(nodeId),
        positioning: "in-flow",
        viewportEscape: false,
      });
    throw new Error(`unexpected native operation: ${operation}`);
  };
  const document = {};
  const target = {
    __krrNodeId: "target",
    getBoundingClientRect: () => ({
      ...targetRect,
      top: targetRect.y,
      right: targetRect.x + targetRect.width,
      bottom: targetRect.y + targetRect.height,
      left: targetRect.x,
    }),
  };
  const observer = {
    root: null,
    __krrRootMargin: [
      { amount: 0, unit: "px" },
      { amount: 0, unit: "px" },
      { amount: 0, unit: "px" },
      { amount: 0, unit: "px" },
    ],
  };
  const install = new Function(
    "document",
    "__krrNativeDom",
    `const __krrLayoutMetrics = () => ({ width: 100, height: 100, scrollX: 0, scrollY: 0 });\n${intersectionImplementation}\nreturn { entry: (observer, target) => __krrIntersectionEntry(observer, target), active: (subject, clip) => __krrActivePolygonIntersection(subject, clip) };`,
  );
  const installed = install(document, nativeDom);
  return { entry: installed.entry(observer, target), active: installed.active, target };
};

export const installStaticLoadHandler = (
  /** @type {LoadElement | null} */ body,
  /** @type {LoadElement | null} */ frameset,
) => {
  const pageGlobal = {};
  /** @type {{loaded?: boolean}} */
  const window = {};
  const document = {
    body,
    querySelector(/** @type {string} */ selector) {
      expect(selector).toBe("html > frameset");
      return frameset;
    },
  };
  /** @type {LoadHandler[]} */
  const eventHandlers = [];
  const install = new Function(
    "globalThis",
    "window",
    "document",
    "__krrLifecyclePropertyOverrides",
    "__krrStoreEventHandler",
    `${bodyLoadHandler}\n${staticBodyLoadHandler}\nreturn globalThis.__krrInstallStaticBodyLoadHandler;`,
  )(
    pageGlobal,
    window,
    document,
    new Map([[pageGlobal, new Map([["load", true]])]]),
    (
      /** @type {[object, string, ((this: object, event: Event) => void) | null]} */ ...arguments_
    ) => eventHandlers.push(arguments_),
  );

  install();
  return { eventHandlers, window };
};
