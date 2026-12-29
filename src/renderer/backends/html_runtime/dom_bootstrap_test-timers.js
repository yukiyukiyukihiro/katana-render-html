import { expect, test } from "bun:test";
import { timerScheduler } from "./dom_bootstrap_test-source.js";

test("timerはclearTimeoutで除外され、明示的なpumpでFIFO実行される", () => {
  expect(timerScheduler).toBeDefined();
  const pageGlobal = {};
  const install = new Function(
    "globalThis",
    `${timerScheduler}\nreturn {setTimeout: globalThis.setTimeout, clearTimeout: globalThis.clearTimeout, run: globalThis.__krrRunTimers};`,
  )(pageGlobal);
  /** @type {string[]} */
  const order = [];
  install.setTimeout(() => order.push("first"), 0);
  const cancelled = install.setTimeout(() => order.push("cancelled"), 0);
  install.setTimeout(() => order.push("last"), 10);
  expect(order).toEqual([]);
  install.clearTimeout(cancelled);
  install.run();
  expect(order).toEqual(["first"]);
  install.run(10);
  expect(order).toEqual(["first", "last"]);
});

test("timerは登録順に関係なく期限順、同一期限では登録順に実行される", () => {
  const install = new Function(
    "globalThis",
    `${timerScheduler}\nreturn {setTimeout: globalThis.setTimeout, run: globalThis.__krrRunTimers};`,
  )({});
  /** @type {string[]} */
  const order = [];
  install.setTimeout(() => order.push("later"), 25);
  install.setTimeout(() => order.push("earlier"), 5);
  install.setTimeout(() => order.push("same-deadline-first"), 5);
  install.run(25);
  install.run();
  install.run();
  expect(order).toEqual(["earlier", "same-deadline-first", "later"]);
});

test("timer callback can cancel a due sibling and enqueue immediate work", () => {
  const install = new Function(
    "globalThis",
    `${timerScheduler}\nreturn {setTimeout: globalThis.setTimeout, clearTimeout: globalThis.clearTimeout, run: globalThis.__krrRunTimers};`,
  )({});
  /** @type {string[]} */
  const order = [];
  let cancelled = 0;
  install.setTimeout(() => {
    order.push("first");
    install.clearTimeout(cancelled);
    install.setTimeout(() => order.push("reentrant"), 0);
  }, 0);
  cancelled = install.setTimeout(() => order.push("cancelled"), 0);
  install.run();
  install.run();
  expect(order).toEqual(["first", "reentrant"]);
});
