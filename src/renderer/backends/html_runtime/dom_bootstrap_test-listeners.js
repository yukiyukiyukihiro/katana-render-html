import { expect, test } from "bun:test";
import {
  dispatchHandler,
  dispatchListenerEntry,
  dispatchListeners,
  dispatchTargetPhase,
} from "./dom_bootstrap_test-source.js";

/** @param {object} target @param {string} type @param {string[]} calls */
const createListenerFailureDispatcher = (target, type, calls) => {
  const entries = [
    {
      callback() {
        calls.push("throwing listener");
        throw new Error("listener failure");
      },
      capture: false,
      once: false,
      passive: false,
    },
    {
      callback() {
        calls.push("following listener");
      },
      capture: false,
      once: false,
      passive: false,
    },
  ];
  return new Function(
    "target",
    "__krrEventTargetListeners",
    "__krrEventHandlers",
    "__krrLifecyclePropertyOverrides",
    "__krrLifecycleEventTypes",
    "__krrElementInstances",
    "__krrSyncEventTarget",
    `${dispatchListenerEntry}\n${dispatchListeners}\n${dispatchHandler}\n${dispatchTargetPhase}\nreturn __krrDispatchTargetPhase;`,
  )(
    target,
    new WeakMap([[target, new Map([[type, entries]])]]),
    new WeakMap(),
    new WeakMap(),
    new Set(["load", "error", "readystatechange", "DOMContentLoaded"]),
    new WeakSet(),
    () => {},
  );
};

test("readystatechange listener例外の後も後続listenerとproperty handlerを呼ぶ", () => {
  expect(dispatchListeners).toBeDefined();
  expect(dispatchListenerEntry).toBeDefined();
  expect(dispatchHandler).toBeDefined();
  expect(dispatchTargetPhase).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  const target = {
    onreadystatechange() {
      calls.push("property");
    },
  };
  const dispatch = createListenerFailureDispatcher(target, "readystatechange", calls);

  expect(() => dispatch(target, { type: "readystatechange" }, false, 2)).toThrow(
    "listener failure",
  );

  expect(calls).toEqual(["throwing listener", "following listener", "property"]);
});

test("resource listener例外の後も後続listenerとproperty handlerを呼ぶ", () => {
  /** @type {string[]} */
  const calls = [];
  /** @type {{onload?: () => void, oncustom?: () => void}} */
  const target = {
    onload() {
      calls.push("property");
    },
  };
  const dispatch = createListenerFailureDispatcher(target, "load", calls);

  expect(() => dispatch(target, { type: "load" }, false, 2)).toThrow("listener failure");
  expect(calls).toEqual(["throwing listener", "following listener", "property"]);
});

test("通常イベントのlistener例外はdispatchを中断して呼び出し元へ伝播する", () => {
  expect(dispatchListenerEntry).toBeDefined();
  /** @type {string[]} */
  const calls = [];
  const target = {};
  const dispatch = createListenerFailureDispatcher(target, "custom", calls);

  expect(() => dispatch(target, { type: "custom" }, false, 2)).toThrow("listener failure");
  expect(calls).toEqual(["throwing listener"]);
});
