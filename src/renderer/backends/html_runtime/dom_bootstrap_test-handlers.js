import { expect, test } from "bun:test";
import {
  beginDispatch,
  dispatchHandler,
  dispatchListenerEntry,
  dispatchListeners,
  dispatchTargetPhase,
  endDispatch,
  installEventTarget,
  listenerOptions,
  throwDeferredListenerError,
} from "./dom_bootstrap_test-source.js";

/** @param {object} target
 * @param {WeakMap<object, Map<string, () => unknown>>} handlers
 * @param {WeakMap<object, Set<string>>} overrides */
const createStoredHandlerDispatcher = (target, handlers, overrides) => {
  return new Function(
    "target",
    "__krrEventHandlers",
    "__krrLifecyclePropertyOverrides",
    "__krrLifecycleEventTypes",
    "__krrElementInstances",
    `${dispatchHandler}\nreturn __krrDispatchHandler;`,
  )(
    target,
    handlers,
    overrides,
    new Set(["load", "error", "readystatechange", "DOMContentLoaded"]),
    new WeakSet([target]),
  );
};

test("visible propertyをdeleteしてもlifecycle Mapのhandlerをdispatchする", () => {
  expect(dispatchHandler).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  /** @type {{onload?: () => void, oncustom?: () => void}} */
  const target = {
    onload() {
      calls.push("visible shadow");
    },
  };
  const handler = () => calls.push("stored handler");
  const handlers = new WeakMap([[target, new Map([["load", handler]])]]);
  const overrides = new WeakMap([[target, new Set(["load"])]]);
  delete target.onload;

  const dispatch = createStoredHandlerDispatcher(target, handlers, overrides);

  dispatch(target, { type: "load", cancelable: false });
  expect(calls).toEqual(["stored handler"]);
});

test("null-cleared lifecycle handler does not fall through while custom expando still dispatches", () => {
  expect(dispatchHandler).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  /** @type {{onload?: () => void, oncustom?: () => void}} */
  const target = {
    onload() {
      calls.push("shadow");
    },
    oncustom() {
      calls.push("custom expando");
    },
  };
  const handlers = new WeakMap([[target, new Map()]]);
  const overrides = new WeakMap([[target, new Set(["load"])]]);
  delete target.onload;

  const dispatch = createStoredHandlerDispatcher(target, handlers, overrides);

  dispatch(target, { type: "load", cancelable: false });
  dispatch(target, { type: "custom", cancelable: false });
  expect(calls).toEqual(["custom expando"]);
});

test("generic dispatchEventでもcaptureのstopImmediatePropagation後にdeferred lifecycle例外を再送出する", () => {
  expect(listenerOptions).toBeDefined();
  expect(installEventTarget).toBeDefined();
  expect(throwDeferredListenerError).toBeDefined();

  class LifecycleEvent {
    constructor(/** @type {string} */ type) {
      this.type = type;
      this.cancelable = false;
      this.defaultPrevented = false;
      this.__krrDispatching = false;
      this.__krrPropagationStopped = false;
      this.__krrImmediatePropagationStopped = false;
    }
    stopImmediatePropagation() {
      this.__krrPropagationStopped = true;
      this.__krrImmediatePropagationStopped = true;
    }
  }
  LifecycleEvent.AT_TARGET = 2;
  const listeners = new WeakMap();
  const target = new Function(
    "Event",
    "__krrEventTargetListeners",
    "__krrEventHandlers",
    "__krrLifecyclePropertyOverrides",
    "__krrLifecycleEventTypes",
    "__krrElementInstances",
    "__krrSyncEventTarget",
    `${listenerOptions}\n${dispatchListenerEntry}\n${dispatchListeners}\n${dispatchHandler}\n${dispatchTargetPhase}\n${beginDispatch}\n${endDispatch}\n${throwDeferredListenerError}\n${installEventTarget}\nreturn __krrInstallEventTarget({});`,
  )(
    LifecycleEvent,
    listeners,
    new WeakMap(),
    new WeakMap(),
    new Set(["load", "error", "readystatechange", "DOMContentLoaded"]),
    new WeakSet(),
    () => {},
  );
  target.addEventListener(
    "load",
    (/** @type {{stopImmediatePropagation(): void}} */ event) => {
      event.stopImmediatePropagation();
      throw new Error("capture failure");
    },
    { capture: true },
  );

  const event = new LifecycleEvent("load");
  expect(() => target.dispatchEvent(event)).toThrow("capture failure");
  expect(event.__krrDispatching).toBe(false);
  if (!("currentTarget" in event) || !("eventPhase" in event))
    throw new Error("dispatched event state missing");
  expect(event.currentTarget).toBeNull();
  expect(event.eventPhase).toBe(0);
});
