import { expect, test } from "bun:test";
import {
  anchorHashGetter,
  dispatchDefaultAction,
  tagNameGetter,
  valueSetter,
} from "./dom_bootstrap_test-source.js";

test("anchor hash getter resolves against the live location and excludes other elements", () => {
  expect(anchorHashGetter).toBeDefined();
  /** @type {Array<[string, string, string | undefined]>} */
  const calls = [];
  /** @type {(operation: string, nodeId: string, baseHref?: string) => unknown} */
  const nativeDom = (operation, nodeId, baseHref) => {
    calls.push([operation, nodeId, baseHref]);
    if (operation === "tagName") return nodeId === "anchor" ? "A" : "DIV";
    if (operation === "anchorHash") {
      return baseHref?.endsWith("#current") ? "#target" : "";
    }
    return undefined;
  };
  const makeElement = new Function(
    "globalThis",
    "__krrNativeDom",
    `return ({__krrNodeId: "anchor", ${tagNameGetter}\n${anchorHashGetter}});`,
  );
  const global = { location: { href: "https://example.test/page#current" } };
  const anchor = makeElement(global, nativeDom);
  expect(anchor.hash).toBe("#target");
  expect(calls).toEqual([
    ["tagName", "anchor", undefined],
    ["anchorHash", "anchor", "https://example.test/page#current"],
  ]);

  calls.length = 0;
  /** @type {(operation: string, nodeId: string, baseHref?: string) => unknown} */
  const otherNativeDom = (operation, nodeId, baseHref) => {
    calls.push([operation, nodeId, baseHref]);
    return "DIV";
  };
  const other = makeElement(global, otherNativeDom);
  expect(other.hash).toBeUndefined();
  expect(calls).toEqual([["tagName", "anchor", undefined]]);
});

test("select value setter uses selection semantics while other form setters retain attributes", () => {
  expect(valueSetter).toBeDefined();
  /** @type {unknown[][]} */
  const calls = [];
  /** @type {(operation: string, ...arguments_: unknown[]) => unknown} */
  const nativeDom = (operation, ...arguments_) => {
    calls.push([operation, ...arguments_]);
    return operation === "tagName" ? "SELECT" : undefined;
  };
  const setter = new Function("__krrNativeDom", `return ({__krrNodeId: "node", ${valueSetter}});`)(
    nativeDom,
  );
  setter.value = "second";
  expect(calls).toEqual([
    ["tagName", "node"],
    ["setSelectValue", "node", "second"],
  ]);

  calls.length = 0;
  /** @type {(operation: string, ...arguments_: unknown[]) => unknown} */
  const inputNativeDom = (operation, ...arguments_) => {
    calls.push([operation, ...arguments_]);
    return operation === "tagName" ? "INPUT" : undefined;
  };
  const inputSetter = new Function(
    "__krrNativeDom",
    `return ({__krrNodeId: "input", ${valueSetter}});`,
  )(inputNativeDom);
  inputSetter.value = "typed";
  expect(calls).toEqual([
    ["tagName", "input"],
    ["setAttribute", "input", "value", "typed"],
  ]);
});

test("clickのform既定動作はsubmit型だけを発火し、disabledと取消しを尊重する", () => {
  expect(dispatchDefaultAction).toBeDefined();
  class FakeEvent {
    static CAPTURING_PHASE = 1;
    static AT_TARGET = 2;
    static BUBBLING_PHASE = 3;
    constructor(
      /** @type {string} */ type,
      /** @type {{bubbles: boolean, cancelable: boolean}} */ options,
    ) {
      this.type = type;
      this.defaultPrevented = false;
      this.bubbles = options.bubbles;
      this.cancelable = options.cancelable;
    }
  }
  const invoke = new Function(
    "Event",
    `${dispatchDefaultAction}\nreturn __krrDispatchDefaultAction;`,
  )(FakeEvent);
  const submit = (
    /** @type {string} */ type,
    /** @type {Record<string, string>} */ attributes = {},
  ) => {
    /** @type {FakeEvent[]} */
    const calls = [];
    const form = { dispatchEvent: (/** @type {FakeEvent} */ event) => calls.push(event) };
    const button = {
      tagName: "BUTTON",
      getAttribute: (/** @type {string} */ name) =>
        attributes[name] ?? (name === "type" ? type : null),
      closest: (/** @type {string} */ selector) => (selector === "form" ? form : null),
    };
    const target = {
      closest: (/** @type {string} */ selector) => (selector === "button" ? button : null),
    };
    invoke(target, { type: "click", defaultPrevented: false });
    return calls;
  };
  expect(submit("submit")).toHaveLength(1);
  expect(submit("button")).toHaveLength(0);
  expect(submit("reset")).toHaveLength(0);
  expect(submit("submit", { disabled: "" })).toHaveLength(0);
  const cancelled = submit("submit");
  expect(cancelled).toHaveLength(1);
  invoke(
    {
      closest: () => ({
        tagName: "BUTTON",
        getAttribute: () => "submit",
        closest: () => ({ dispatchEvent: () => {} }),
      }),
    },
    { type: "click", defaultPrevented: true },
  );
});
