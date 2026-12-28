import { expect, test } from "bun:test";
import {
  beginDispatch,
  dispatchBubble,
  dispatchCapture,
  dispatchElementEvent,
  dispatchElementPhase,
  dispatchHandler,
  dispatchListenerEntry,
  dispatchListeners,
  dispatchTarget,
  dispatchTargetPhase,
  endDispatch,
  throwDeferredListenerError,
} from "./dom_bootstrap_test-source.js";

test("DOMContentLoaded listenerの例外後も後続listenerとproperty handlerを実行してから再送出する", () => {
  expect(dispatchListenerEntry).toBeDefined();
  expect(dispatchListeners).toBeDefined();
  expect(dispatchHandler).toBeDefined();
  expect(dispatchTargetPhase).toBeDefined();

  const dispatchTargetPhaseForTest = new Function(
    "__krrEventTargetListeners",
    "__krrEventHandlers",
    "__krrLifecyclePropertyOverrides",
    "__krrLifecycleEventTypes",
    "__krrElementInstances",
    "__krrSyncEventTarget",
    `${dispatchListenerEntry}\n${dispatchListeners}\n${dispatchHandler}\n${dispatchTargetPhase}\nreturn __krrDispatchTargetPhase;`,
  );
  /** @type {string[]} */
  const order = [];
  const target = {
    onDOMContentLoaded() {
      order.push("property");
    },
  };
  const listeners = new Map([
    [
      "DOMContentLoaded",
      [
        {
          callback() {
            order.push("first");
            throw new Error("listener failure");
          },
          capture: false,
          once: false,
          passive: false,
        },
        {
          callback() {
            order.push("second");
          },
          capture: false,
          once: false,
          passive: false,
        },
      ],
    ],
  ]);
  const eventTargetListeners = new WeakMap([[target, listeners]]);
  const dispatch = dispatchTargetPhaseForTest(
    eventTargetListeners,
    new WeakMap(),
    new WeakMap(),
    new Set(["load", "error", "readystatechange", "DOMContentLoaded"]),
    new WeakSet(),
    () => {},
  );
  const event = { type: "DOMContentLoaded", __krrImmediatePropagationStopped: false };

  expect(() => dispatch(target, event, false, 2)).toThrow("listener failure");
  expect(order).toEqual(["first", "second", "property"]);
});

test.each(["DOMContentLoaded", "load"])(
  "%sのcapture listenerがstopImmediatePropagationしてもdeferred exceptionを再送出する",
  (type) => {
    expect(dispatchElementPhase).toBeDefined();
    expect(dispatchElementEvent).toBeDefined();
    expect(beginDispatch).toBeDefined();
    expect(endDispatch).toBeDefined();

    const pageGlobal = { __krrNodeId: "window" };
    const pageDocument = { __krrNodeId: "document" };
    const target = type === "load" ? pageGlobal : pageDocument;
    const listeners = new WeakMap([
      [
        pageGlobal,
        new Map([
          [
            type,
            [
              {
                callback(/** @type {{stopImmediatePropagation(): void}} */ event) {
                  event.stopImmediatePropagation();
                  throw new Error(`${type} capture failure`);
                },
                capture: true,
                once: false,
                passive: false,
              },
            ],
          ],
        ]),
      ],
    ]);
    class LifecycleEvent {
      constructor(/** @type {string} */ eventType) {
        this.type = eventType;
        this.bubbles = false;
        this.cancelable = false;
        this.__krrImmediatePropagationStopped = false;
        this.__krrPropagationStopped = false;
      }
      stopImmediatePropagation() {
        this.__krrImmediatePropagationStopped = true;
        this.__krrPropagationStopped = true;
      }
    }
    Object.assign(LifecycleEvent, { CAPTURING_PHASE: 1, AT_TARGET: 2, BUBBLING_PHASE: 3 });
    const dispatch = new Function(
      "window",
      "document",
      "Event",
      "__krrNativeDom",
      "__krrElement",
      "__krrEventTargetListeners",
      "__krrEventHandlers",
      "__krrLifecyclePropertyOverrides",
      "__krrLifecycleEventTypes",
      "__krrElementInstances",
      "__krrSyncEventTarget",
      `${dispatchListenerEntry}\n${dispatchListeners}\n${dispatchHandler}\n${dispatchTargetPhase}\n${dispatchElementPhase}\n${beginDispatch}\n${endDispatch}\n${throwDeferredListenerError}\n${dispatchCapture}\n${dispatchTarget}\n${dispatchBubble}\n${dispatchElementEvent}\nreturn __krrDispatchElementEvent;`,
    )(
      pageGlobal,
      pageDocument,
      LifecycleEvent,
      (/** @type {string} */ operation, /** @type {string} */ nodeId) =>
        operation === "eventPath" ? [nodeId] : null,
      (/** @type {string} */ nodeId) =>
        nodeId === "window" ? pageGlobal : nodeId === "document" ? pageDocument : undefined,
      listeners,
      new WeakMap(),
      new WeakMap(),
      new Set(["load", "error", "readystatechange", "DOMContentLoaded"]),
      new WeakSet(),
      () => {},
    );

    expect(() => dispatch(target, new LifecycleEvent(type))).toThrow(`${type} capture failure`);
  },
);
