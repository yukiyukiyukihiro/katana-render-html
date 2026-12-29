/** @typedef {import("./dom_bootstrap_test-source.js").ImageFixture} ImageFixture */
/** @typedef {import("./dom_bootstrap_test-source.js").FrameFixture} FrameFixture */

import { expect, test } from "bun:test";
import { createWindowLoadDispatcher } from "./dom_bootstrap_test-documents.js";
import { dispatchPendingLocalFrames, dispatchWindowLoad } from "./dom_bootstrap_test-source.js";

/** @param {string[]} calls @param {string} eventType
 * @param {(images: ImageFixture[], added: ImageFixture) => unknown} append */
const createAppendingImageDispatcher = (calls, eventType, append) => {
  /** @type {ImageFixture[]} */
  const images = [];
  const addedImage = {
    getAttribute: () => "valid",
    dispatchEvent: (/** @type {{type: string}} */ event) => calls.push(`added:${event.type}`),
  };
  images.push({
    getAttribute: () => (eventType === "error" ? "broken" : "valid"),
    dispatchEvent(/** @type {{type: string}} */ event) {
      calls.push(`first:${event.type}`);
      if (event.type === eventType) append(images, addedImage);
    },
  });
  return createWindowLoadDispatcher(images, calls);
};

test("image load handlerが同期的に追加したimgもWindow load前にdispatchする", async () => {
  expect(dispatchWindowLoad).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  const dispatch = createAppendingImageDispatcher(calls, "load", (images, addedImage) =>
    images.push(addedImage),
  );

  await dispatch();
  expect(calls).toEqual(["first:load", "added:load", "window"]);
});

test("image error handlerが同期的に追加したimgもWindow load前にdispatchする", async () => {
  expect(dispatchWindowLoad).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  const dispatch = createAppendingImageDispatcher(calls, "error", (images, addedImage) =>
    images.push(addedImage),
  );

  await dispatch();
  expect(calls).toEqual(["first:error", "added:load", "window"]);
});

test("image load handlerのPromise microtaskで追加したimgもWindow load前にdispatchする", async () => {
  expect(dispatchWindowLoad).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  const dispatch = createAppendingImageDispatcher(calls, "load", (images, addedImage) =>
    Promise.resolve().then(() => images.push(addedImage)),
  );

  await dispatch();
  expect(calls).toEqual(["first:load", "added:load", "window"]);
});

test("画像dispatch間でmicrotaskを実行してから次の画像をdispatchする", async () => {
  expect(dispatchWindowLoad).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  const images = [
    {
      getAttribute: () => "valid",
      dispatchEvent(/** @type {{type: string}} */ event) {
        calls.push(`first:${event.type}`);
        queueMicrotask(() => calls.push("microtask"));
      },
    },
    {
      getAttribute: () => "valid",
      dispatchEvent: (/** @type {{type: string}} */ event) => calls.push(`second:${event.type}`),
    },
  ];
  const dispatch = createWindowLoadDispatcher(images, calls);

  await dispatch();
  expect(calls).toEqual(["first:load", "microtask", "second:load", "window"]);
});

test("image handlerが無限にimgを追加してもdispatch数を1024件に制限する", async () => {
  expect(dispatchWindowLoad).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  /** @type {ImageFixture[]} */
  const images = [];
  const createImage = () => ({
    getAttribute: () => "valid",
    dispatchEvent(/** @type {{type: string}} */ event) {
      if (event.type === "load") {
        calls.push("image");
        images.push(createImage());
      }
    },
  });
  images.push(createImage());
  const dispatch = createWindowLoadDispatcher(images, calls);

  await dispatch();
  expect(calls.filter((call) => call === "image")).toHaveLength(1024);
  expect(calls.at(-1)).toBe("window");
});

test("image handlerが追加したlocal iframeをbounded fixed-pointでWindow load前にdispatchする", async () => {
  expect(dispatchPendingLocalFrames).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  /** @type {ImageFixture[]} */
  const images = [];
  /** @type {FrameFixture[]} */
  const frames = [];
  images.push({
    getAttribute: () => "valid",
    dispatchEvent(/** @type {{type: string}} */ event) {
      calls.push(`image:${event.type}`);
      if (event.type === "load") {
        frames.push({
          contentDocument: {},
          dispatchEvent(/** @type {{type: string}} */ frameEvent) {
            calls.push(`frame:${frameEvent.type}`);
          },
        });
      }
    },
  });
  const dispatch = createWindowLoadDispatcher(images, calls, frames);

  await dispatch();
  expect(calls).toEqual(["image:load", "frame:load", "window"]);
});

test("local iframe dispatch間でmicrotaskを実行してから次のiframeをdispatchする", async () => {
  expect(dispatchWindowLoad).toBeDefined();

  /** @type {string[]} */
  const calls = [];
  const frames = [
    {
      contentDocument: {},
      dispatchEvent(/** @type {{type: string}} */ event) {
        calls.push(`first:${event.type}`);
        queueMicrotask(() => calls.push("microtask"));
      },
    },
    {
      contentDocument: {},
      dispatchEvent: (/** @type {{type: string}} */ event) => calls.push(`second:${event.type}`),
    },
  ];
  const dispatch = createWindowLoadDispatcher([], calls, frames);

  await dispatch();
  expect(calls).toEqual(["first:load", "microtask", "second:load", "window"]);
});
