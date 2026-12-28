/** @typedef {import("./dom_bootstrap_test-source.js").LoadElement} LoadElement */

import { expect, test } from "bun:test";
import { installStaticLoadHandler } from "./dom_bootstrap_test-observers.js";
import {
  bodyLoadHandler,
  getAttributeMethod,
  imageLoadEventType,
  imageSrcProperties,
  nativeDomCapture,
  setAttributeMethod,
  staticBodyLoadHandler,
} from "./dom_bootstrap_test-source.js";

test("image.src propertyとsetAttributeがnative src属性へ反映されload/error判定される", () => {
  expect(imageSrcProperties).toBeDefined();
  expect(setAttributeMethod).toBeDefined();
  expect(imageLoadEventType).toBeDefined();

  const attributes = new Map();
  const bridge = (
    /** @type {string} */ operation,
    /** @type {string} */ _nodeId,
    /** @type {string} */ name,
    /** @type {string} */ value,
  ) => {
    if (operation === "setAttribute") {
      attributes.set(name, value);
      return null;
    }
    if (operation === "getAttribute") return attributes.get(name) ?? null;
    if (operation === "validateImageDataUrl")
      return _nodeId.includes(";base64,AA==") ? "load" : "error";
    throw new Error(`unexpected native operation: ${operation}`);
  };
  const elementPrototype = new Function(
    "globalThis",
    "__krrPrevalidatedImageEvents",
    `const __krrNativeDom = globalThis.__krr_dom;
const __krrNormalizeLifecycleEventType = () => null;
const __krrIsWindowLoadNode = () => false;
const __krrInstallBodyLoadHandler = () => {};
const __krrInstallInlineHandler = () => {};
return ({${imageSrcProperties}\n${getAttributeMethod}\n${setAttributeMethod}});`,
  )({ __krr_dom: bridge }, new WeakMap());
  const image = Object.assign(Object.create(elementPrototype), { __krrNodeId: "image-1" });
  const getImageLoadEventType = new Function(
    "globalThis",
    "__krrPrevalidatedImageEvents",
    `${nativeDomCapture}\n${imageLoadEventType}\nreturn __krrImageLoadEventType;`,
  )({ __krr_dom: bridge }, new WeakMap());

  image.src = "data:image/png;base64,AA==";
  expect(image.src).toBe("data:image/png;base64,AA==");
  expect(getImageLoadEventType(image, image.getAttribute("src"))).toBe("load");

  image.setAttribute("src", "data:image/png;base64,invalid");
  expect(image.src).toBe("data:image/png;base64,invalid");
  expect(getImageLoadEventType(image, image.getAttribute("src"))).toBe("error");
});

test("document.bodyがないframesetのonloadをWindow load handlerとして登録する", () => {
  expect(bodyLoadHandler).toBeDefined();
  expect(staticBodyLoadHandler).toBeDefined();

  /** @type {LoadElement} */
  const frameset = {
    getAttribute: (/** @type {string} */ name) => (name === "onload" ? "this.loaded = true" : null),
  };
  const { eventHandlers, window } = installStaticLoadHandler(null, frameset);

  expect(eventHandlers).toHaveLength(1);
  const loadHandler = eventHandlers[0];
  if (!loadHandler) throw new Error("load handler missing");
  expect(loadHandler[0]).toBe(window);
  expect(loadHandler[1]).toBe("load");
  if (!loadHandler[2]) throw new Error("load callback missing");
  loadHandler[2].call(window, new Event("load"));
  expect(frameset.loaded).toBe(true);
  expect(window.loaded).toBeUndefined();
});

test("document.bodyがある場合は従来どおりbodyのonloadをWindow load handlerとして登録する", () => {
  /** @type {LoadElement} */
  const body = {
    getAttribute: (/** @type {string} */ name) => (name === "onload" ? "this.loaded = true" : null),
  };
  /** @type {LoadElement} */
  const frameset = { getAttribute: () => "this.loaded = false" };
  const { eventHandlers, window } = installStaticLoadHandler(body, frameset);

  expect(eventHandlers).toHaveLength(1);
  const loadHandler = eventHandlers[0];
  if (!loadHandler) throw new Error("load handler missing");
  if (!loadHandler[2]) throw new Error("load callback missing");
  loadHandler[2].call(window, new Event("load"));
  expect(body.loaded).toBe(true);
  expect(frameset.loaded).toBeUndefined();
});
