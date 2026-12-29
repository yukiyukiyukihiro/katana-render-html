import type { JsonValue } from "./dynamic-state";

export function inspectTypographyBoundary({ state }: { state: string; width: number }): JsonValue {
  const fractional = (): JsonValue => {
    const element = document.querySelector(".mixed");
    if (!element) throw new Error("Typography boundary target missing");
    const style = getComputedStyle(element);
    if (style.fontSize !== "13.1px" || !style.lineHeight.includes("px"))
      throw new Error("fractional typography boundary missing");
    return { fontSize: style.fontSize, lineHeight: style.lineHeight };
  };
  const nowrap = (): JsonValue => {
    const element = document.querySelector(".nowrap");
    if (!element) throw new Error("Typography boundary target missing");
    if (
      getComputedStyle(element).whiteSpace !== "nowrap" ||
      element.scrollWidth <= element.clientWidth
    )
      throw new Error("nowrap clipping boundary missing");
    return { whiteSpace: "nowrap", overflow: element.scrollWidth - element.clientWidth };
  };
  const longLine = (): JsonValue => {
    const element = document.querySelector("#long-line");
    if (!element) throw new Error("Typography boundary target missing");
    const range = document.createRange();
    range.selectNodeContents(element);
    const lineCount = range.getClientRects().length;
    if (lineCount < 2) throw new Error("authored long-line does not wrap");
    return { lineCount };
  };
  const mixed = (): JsonValue => {
    const element = document.querySelector(".mixed");
    if (!element) throw new Error("Typography boundary target missing");
    const text = element.textContent ?? "";
    if (
      !/[\u3040-\u30ff\u4e00-\u9fff]/.test(text) ||
      !/[A-Za-z]/.test(text) ||
      !element.querySelector("strong")
    )
      throw new Error("mixed typography boundary missing");
    return { mixedScripts: true, strong: true, fontReady: document.fonts.status === "loaded" };
  };
  switch (state) {
    case "fractional-metrics":
      return fractional();
    case "nowrap":
      return nowrap();
    case "long-line":
      return longLine();
    case "ja-en-mixed":
      return mixed();
    default:
      throw new Error(`Unknown typography state: ${state}`);
  }
}

export function inspectLayoutBoundary({
  state,
  width,
}: {
  state: string;
  width: number;
}): JsonValue {
  if (state === "narrow-viewport") {
    const cards = [...document.querySelectorAll(".flex>.card")];
    const first = cards.at(0);
    const second = cards.at(1);
    if (!first || !second || cards.length !== 2)
      throw new Error("responsive flex boundary targets missing");
    const firstTop = first.getBoundingClientRect().top;
    const secondTop = second.getBoundingClientRect().top;
    const wrapped = secondTop > firstTop;
    if (wrapped !== width <= 700) throw new Error(`responsive flex wrapping differs at ${width}px`);
    return {
      width,
      wrapped,
      rows: new Set(cards.map((card) => Math.round(card.getBoundingClientRect().top))).size,
    };
  }
  if (state === "multi-column") {
    const cards = [...document.querySelectorAll(".grid>.card")];
    const grid = document.querySelector(".grid");
    const first = cards.at(0);
    const second = cards.at(1);
    if (
      !grid ||
      !first ||
      !second ||
      getComputedStyle(grid).display !== "grid" ||
      cards.length !== 2 ||
      second.getBoundingClientRect().left <= first.getBoundingClientRect().left
    )
      throw new Error("grid columns boundary missing");
    return { columns: 2 };
  }
  const element = document.querySelector("#min-content");
  if (!element) throw new Error("min-content target missing");
  const range = document.createRange();
  range.selectNodeContents(element);
  const lineCount = range.getClientRects().length;
  if (lineCount < 2 || !element.textContent?.includes("unbreakabletoken"))
    throw new Error("min-content wrapping boundary missing");
  return { wraps: true, lineCount, unbreakableToken: true };
}
