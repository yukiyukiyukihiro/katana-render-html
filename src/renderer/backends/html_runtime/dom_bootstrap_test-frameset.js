/** @typedef {import("./dom_bootstrap_test-source.js").LoadHandler} LoadHandler */

import { expect, test } from "bun:test";
import {
  bodyLoadHandler,
  nativeDomCapture,
  routeWindowLoadElement,
  staticBodyLoadHandler,
  windowLoadNodeCheck,
} from "./dom_bootstrap_test-source.js";

test("bodyがある文書内のforeign framesetはWindow load handlerにならない", () => {
  expect(bodyLoadHandler).toBeDefined();
  expect(staticBodyLoadHandler).toBeDefined();

  const foreignFrameset = { getAttribute: (/** @type {string} */ _name) => "this.loaded = true" };
  const pageGlobal = {};
  /** @type {{loaded?: boolean}} */
  const window = {};
  const document = {
    body: { getAttribute: () => null },
    querySelector(/** @type {string} */ selector) {
      throw new Error(`unexpected selector: ${selector}`);
    },
  };
  /** @type {LoadHandler[]} */
  const eventHandlers = [];
  new Function(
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
    new Map(),
    (
      /** @type {[object, string, ((this: object, event: Event) => void) | null]} */ ...arguments_
    ) => eventHandlers.push(arguments_),
  )();

  expect(foreignFrameset.getAttribute("onload")).toBe("this.loaded = true");
  expect(eventHandlers).toHaveLength(1);
  const loadHandler = eventHandlers[0];
  if (!loadHandler) throw new Error("load handler missing");
  expect(loadHandler[0]).toBe(window);
  expect(loadHandler[2]).toBeNull();
});

test("後からcurrent bodyまたはframesetになった要素のload handlerをWindowへ移す", () => {
  expect(windowLoadNodeCheck).toBeDefined();
  expect(routeWindowLoadElement).toBeDefined();

  for (const nodeName of ["body", "frameset"]) {
    /** @type {Record<string, string | null>} */
    const current = { body: null, frameset: null };
    const pageGlobal = {
      __krr_dom: (/** @type {string} */ _operation, /** @type {string} */ selector) =>
        current[selector === "html > frameset" ? "frameset" : selector],
    };
    const isWindowLoadNode = new Function(
      "globalThis",
      `${nativeDomCapture}\n${windowLoadNodeCheck}\nreturn __krrIsWindowLoadNode;`,
    )(pageGlobal);
    /** @type {WeakMap<object, Map<string, (this: object) => void>>} */
    const handlers = new WeakMap();
    const store = (
      /** @type {object} */ target,
      /** @type {string} */ type,
      /** @type {((this: object) => void) | null} */ handler,
    ) => {
      const targetHandlers = handlers.get(target) ?? new Map();
      if (handler === null) targetHandlers.delete(type);
      else targetHandlers.set(type, handler);
      handlers.set(target, targetHandlers);
    };
    /** @type {{loaded?: boolean}} */
    const window = {};
    const route = new Function(
      "window",
      "__krrIsWindowLoadNode",
      "__krrEventHandlers",
      "__krrStoreEventHandler",
      `${routeWindowLoadElement}\nreturn __krrRouteWindowLoadElement;`,
    )(window, isWindowLoadNode, handlers, store);
    const element = { __krrNodeId: nodeName };
    /** @type {object | undefined} */
    let calledWith;
    store(
      element,
      "load",
      /** @this {object} */ function handler() {
        calledWith = this;
      },
    );

    expect(route(element)).toBe(false);
    current[nodeName] = nodeName;
    expect(route(element)).toBe(true);
    const windowHandlers = handlers.get(window);
    const routedHandler = windowHandlers?.get("load");
    if (!routedHandler) throw new Error("load handler missing");
    routedHandler.call(window);
    expect(calledWith).toBe(element);
    const elementHandlers = handlers.get(element);
    if (!elementHandlers) throw new Error("element handlers missing");
    expect(elementHandlers.has("load")).toBe(false);
  }
});

test("bodyがない文書でもforeign framesetはWindow loadへroutingしない", () => {
  expect(nativeDomCapture).toBeDefined();
  expect(windowLoadNodeCheck).toBeDefined();

  /** @type {string[]} */
  const selectors = [];
  const nativeBridge = (/** @type {string} */ _operation, /** @type {string} */ selector) => {
    selectors.push(selector);
    if (selector === "frameset") return "foreign-frameset";
    return null;
  };
  const isWindowLoadNode = new Function(
    "globalThis",
    `${nativeDomCapture}\n${windowLoadNodeCheck}\nreturn __krrIsWindowLoadNode;`,
  )({ __krr_dom: nativeBridge });

  expect(isWindowLoadNode("foreign-frameset")).toBe(false);
  expect(selectors).toEqual(["body", "html > frameset"]);
});
