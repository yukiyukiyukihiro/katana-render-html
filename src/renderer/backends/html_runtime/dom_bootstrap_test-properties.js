import { expect, test } from "bun:test";
import {
  activeElementGetter,
  focusedNodeImplementation,
  hiddenGetter,
  imageLoadEventType,
  nativeDomCapture,
  tagNameGetter,
  valueGetter,
} from "./dom_bootstrap_test-source.js";

test("画像検証はページコードがglobalThis.__krr_domを置換してもnative bridgeを使う", () => {
  expect(nativeDomCapture).toBeDefined();
  expect(imageLoadEventType).toBeDefined();

  /** @type {unknown[][]} */
  const calls = [];
  const nativeBridge = (/** @type {unknown[]} */ ...arguments_) => {
    calls.push(arguments_);
    return "load";
  };
  const pageGlobal = { __krr_dom: nativeBridge };
  const getImageLoadEventType = new Function(
    "globalThis",
    "__krrPrevalidatedImageEvents",
    `${nativeDomCapture}\n${imageLoadEventType}\nreturn __krrImageLoadEventType;`,
  )(pageGlobal, new WeakMap());

  pageGlobal.__krr_dom = () => "error";

  expect(getImageLoadEventType(null, "data:image/png;base64,AA==")).toBe("load");
  expect(calls).toEqual([["validateImageDataUrl", "data:image/png;base64,AA=="]]);
});

test("DOM property getters preserve native HTML values and activeElement wrapper identity", () => {
  expect(focusedNodeImplementation).toBeDefined();
  expect(activeElementGetter).toBeDefined();
  expect(tagNameGetter).toBeDefined();
  expect(valueGetter).toBeDefined();
  expect(hiddenGetter).toBeDefined();
  const wrappers = new Map([
    ["42", { __krrNodeId: "42" }],
    ["43", { __krrNodeId: "43" }],
  ]);
  const body = { __krrNodeId: "body" };
  /** @type {(nodeId: unknown) => unknown} */
  const elementForNode = (nodeId) => {
    if (!wrappers.has(String(nodeId))) throw new Error("unknown wrapper id");
    return wrappers.get(String(nodeId));
  };
  /** @type {(operation: string, nodeId: unknown) => string} */
  const nativeDomForActiveElement = (operation, nodeId) =>
    operation === "isConnected" && nodeId === "42" ? "1" : "0";
  const activeElement = new Function(
    "globalThis",
    "__krrElement",
    "__krrNativeDom",
    "body",
    `${focusedNodeImplementation}\nconst document = {get body() { return body; }, ${activeElementGetter}}; return {document, set: globalThis.__krrSetFocusedNodeId};`,
  )({ __krrElement: undefined }, elementForNode, nativeDomForActiveElement, body);
  expect(activeElement.document.activeElement).toBe(body);
  activeElement.set("42");
  expect(activeElement.document.activeElement).toBe(wrappers.get("42"));
  activeElement.set("43");
  expect(activeElement.document.activeElement).toBe(body);
  activeElement.set("999");
  expect(activeElement.document.activeElement).toBe(body);
  activeElement.set(null);
  expect(activeElement.document.activeElement).toBe(body);
  activeElement.set("999");
  expect(activeElement.document.activeElement).toBe(body);
  expect(() => activeElement.set(1)).toThrow(TypeError);
  expect(() => activeElement.set("1e2")).toThrow(TypeError);

  /** @type {unknown[][]} */
  const calls = [];
  /** @type {string | undefined} */
  let nativeValue = "DIV";
  /** @type {(operation: string, nodeId: string) => unknown} */
  const nativeDom = (operation, nodeId) => {
    calls.push([operation, nodeId]);
    if (operation === "tagName") return "DIV";
    if (operation === "value") return nativeValue;
    if (operation === "hidden") return "1";
    return undefined;
  };
  const element = new Function(
    "__krrNativeDom",
    `return ({__krrNodeId: "node", ${tagNameGetter}\n${valueGetter}\n${hiddenGetter}});`,
  )(nativeDom);
  expect(element.tagName).toBe("DIV");
  nativeValue = undefined;
  expect(element.value).toBeUndefined();
  expect(element.hidden).toBe(true);
  expect(calls).toEqual([
    ["tagName", "node"],
    ["value", "node"],
    ["hidden", "node"],
  ]);
});
