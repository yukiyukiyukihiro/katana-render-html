import { expect, test } from "bun:test";
import { installIntersectionHarness } from "./dom_bootstrap_test-observers.js";

/** @param {[number, number][]} corners @param {number} width @param {number} height @param {[boolean, boolean] | undefined} activeAxes */
const clipMetadata = (corners, width, height, activeAxes) => ({
  owner: "ancestor",
  activeAxes,
  x: Math.min(...corners.map(([x]) => x)),
  y: Math.min(...corners.map(([, y]) => y)),
  width,
  height,
  corners: /** @type {[number, number][]} */ (corners),
  radiusX: 0,
  radiusY: 0,
  radii: /** @type {[number, number][]} */ ([
    [0, 0],
    [0, 0],
    [0, 0],
    [0, 0],
  ]),
});

test("IntersectionObserverは高さ0のx軸clipでもx半平面を保持する", () => {
  /** @type {[number, number][]} */
  const corners = [
    [20, 20],
    [60, 20],
    [60, 20],
    [20, 20],
  ];
  const { entry } = installIntersectionHarness(clipMetadata(corners, 40, 0, [true, false]));
  expect(entry.intersectionRect).toEqual({
    x: 20,
    y: 0,
    width: 40,
    height: 100,
    top: 0,
    right: 60,
    bottom: 100,
    left: 20,
  });
  expect(entry.intersectionRatio).toBeCloseTo(0.4);
  expect(entry.isIntersecting).toBe(true);
});

test("IntersectionObserverは幅0のy軸clipでもy半平面を保持する", () => {
  /** @type {[number, number][]} */
  const corners = [
    [20, 20],
    [20, 20],
    [20, 60],
    [20, 60],
  ];
  const { entry } = installIntersectionHarness(clipMetadata(corners, 0, 40, [false, true]));
  expect(entry.intersectionRatio).toBeCloseTo(0.4);
  expect(entry.isIntersecting).toBe(true);
});

test("IntersectionObserverは回転した高さ0のclipでも選択軸を維持する", () => {
  /** @type {[number, number][]} */
  const corners = [
    [29.2893218813, 29.2893218813],
    [70.7106781187, 70.7106781187],
    [70.7106781187, 70.7106781187],
    [29.2893218813, 29.2893218813],
  ];
  const { entry } = installIntersectionHarness(
    clipMetadata(corners, 41.4213562374, 0, [true, false]),
  );
  expect(entry.intersectionRatio).toBeGreaterThan(0);
  expect(entry.isIntersecting).toBe(true);
});

test("IntersectionObserverは選択軸の幅0をedge adjacencyとして扱う", () => {
  /** @type {[number, number][]} */
  const corners = [
    [40, 20],
    [40, 20],
    [40, 60],
    [40, 60],
  ];
  const { entry } = installIntersectionHarness(clipMetadata(corners, 0, 40, [true, false]));
  expect(entry.intersectionRatio).toBe(0);
  expect(entry.isIntersecting).toBe(true);
});

test("IntersectionObserverはancestor片軸clipをroot境界へ二重適用しない", () => {
  /** @type {[number, number][]} */
  const corners = [
    [0, 0],
    [100, 0],
    [100, 40],
    [0, 40],
  ];
  const { entry } = installIntersectionHarness(clipMetadata(corners, 100, 40, [true, false]), {
    x: 0,
    y: 0,
    width: 500,
    height: 400,
  });
  expect(entry.intersectionRect).toEqual({
    x: 0,
    y: 0,
    width: 100,
    height: 100,
    top: 0,
    right: 100,
    bottom: 100,
    left: 0,
  });
  expect(entry.intersectionRatio).toBeCloseTo(0.05);
  expect(entry.isIntersecting).toBe(true);
});

test("IntersectionObserverはactiveAxes欠落を両軸有効として解釈しない", () => {
  /** @type {[number, number][]} */
  const corners = [
    [20, 20],
    [60, 20],
    [60, 60],
    [20, 60],
  ];
  const { entry } = installIntersectionHarness(clipMetadata(corners, 40, 40, undefined));
  expect(entry.intersectionRatio).toBe(0);
  expect(entry.isIntersecting).toBe(false);
});
