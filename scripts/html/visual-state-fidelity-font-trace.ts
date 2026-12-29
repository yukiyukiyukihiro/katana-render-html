import type { Page } from "playwright";
import type {
  ChromeFontObservation,
  ChromeSelectedFont,
} from "./visual-state-fidelity-font-request";

interface ChromeFontDomNode {
  nodeId: number;
  nodeType: number;
  children?: ChromeFontDomNode[];
  shadowRoots?: ChromeFontDomNode[];
  pseudoElements?: ChromeFontDomNode[];
  contentDocument?: ChromeFontDomNode;
  templateContent?: ChromeFontDomNode;
}

export function chromeFontTextNodeIds(root: ChromeFontDomNode): number[] {
  const pending = [root];
  const visited = new Set<number>();
  const textNodes: number[] = [];
  while (pending.length > 0) {
    const node = pending.pop();
    if (!node || visited.has(node.nodeId)) continue;
    visited.add(node.nodeId);
    if (node.nodeType === 3) {
      if (!Number.isSafeInteger(node.nodeId) || node.nodeId <= 0)
        throw new Error("Chrome text node has no live DOM identity");
      textNodes.push(node.nodeId);
    }
    pending.push(...chromeFontDescendants(node));
  }
  return textNodes.sort((left, right) => left - right);
}

function chromeFontDescendants(node: ChromeFontDomNode): ChromeFontDomNode[] {
  return [
    ...(node.children ?? []),
    ...(node.shadowRoots ?? []),
    ...(node.pseudoElements ?? []),
    ...(node.contentDocument ? [node.contentDocument] : []),
    ...(node.templateContent ? [node.templateContent] : []),
  ];
}

function accumulateChromeFont(
  selected: Map<string, ChromeSelectedFont>,
  font: ChromeSelectedFont,
): string | undefined {
  if (
    !font.familyName ||
    !font.postScriptName ||
    !Number.isSafeInteger(font.glyphCount) ||
    font.glyphCount < 0
  )
    return "CDP returned an incomplete selected-font identity";
  const key = JSON.stringify([font.familyName, font.postScriptName, font.isCustomFont]);
  const glyphCount = (selected.get(key)?.glyphCount ?? 0) + font.glyphCount;
  if (!Number.isSafeInteger(glyphCount))
    return "CDP selected-font glyph count exceeds a safe integer";
  selected.set(key, { ...font, glyphCount });
  return undefined;
}

export async function captureChromePlatformFonts(page: Page): Promise<ChromeFontObservation> {
  const session = await page.context().newCDPSession(page);
  try {
    await session.send("DOM.enable");
    await session.send("CSS.enable");
    const { root } = await session.send("DOM.getDocument", { depth: -1, pierce: true });
    const selected = new Map<string, ChromeSelectedFont>();
    const unknownReasons: string[] = [];
    // Chromiumの祖先node照会はlayoutの2層までなので、実TextNodeを個別に観測する。
    for (const nodeId of chromeFontTextNodeIds(root)) {
      const { fonts } = await session.send("CSS.getPlatformFontsForNode", { nodeId });
      for (const font of fonts) {
        if (font.glyphCount === 0) continue;
        const reason = accumulateChromeFont(selected, font);
        if (reason) unknownReasons.push(reason);
      }
    }
    const selectedFonts = [...selected.entries()]
      .sort(([left], [right]) => left.localeCompare(right))
      .map(([, font]) => font);
    if (selectedFonts.length === 0)
      unknownReasons.push("CDP reported no platform font with rendered glyphs");
    return { selectedFonts, unknownReasons };
  } catch (error) {
    return {
      selectedFonts: [],
      unknownReasons: [`CDP platform-font observation failed: ${String(error)}`],
    };
  } finally {
    await session.detach();
  }
}

export type ChromeFontReadiness = { status: "loaded" };

export async function awaitChromeFontsReady(page: Page): Promise<ChromeFontReadiness> {
  const status = await page.evaluate(async () => {
    await document.fonts.ready;
    return document.fonts.status;
  });
  if (status !== "loaded") throw new Error(`Chrome fonts are not ready: ${status}`);
  return { status: "loaded" };
}
