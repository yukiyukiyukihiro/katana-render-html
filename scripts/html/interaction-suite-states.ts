import {
  INTERACTIONS,
  type InteractionName,
  type InteractionState,
  type InteractionSuiteResult,
} from "./interaction-suite-protocol";

export function compareInteractionStates(
  chrome: Partial<InteractionState>,
  krr: Partial<InteractionState>,
): InteractionSuiteResult["comparisons"] {
  return Object.fromEntries(
    INTERACTIONS.map((name) => {
      const left = chrome[name];
      const right = krr[name];
      const mismatches: string[] = [];
      if (left === undefined || right === undefined) mismatches.push("state missing");
      else if (!sameInteractionState(name, left, right))
        mismatches.push(`Chrome=${JSON.stringify(left)} KRR=${JSON.stringify(right)}`);
      return [name, { passed: mismatches.length === 0, mismatches }];
    }),
  ) as InteractionSuiteResult["comparisons"];
}

function sameInteractionState(
  name: InteractionName,
  left: InteractionState[InteractionName],
  right: InteractionState[InteractionName],
): boolean {
  switch (name) {
    case "link":
      return (left as InteractionState["link"]).url === (right as InteractionState["link"]).url;
    case "scroll": {
      const leftScroll = left as InteractionState["scroll"];
      const rightScroll = right as InteractionState["scroll"];
      return (
        leftScroll.scrollY === rightScroll.scrollY &&
        leftScroll.contentHeight === rightScroll.contentHeight &&
        leftScroll.viewportHeight === rightScroll.viewportHeight
      );
    }
    case "form":
      return (
        (left as InteractionState["form"]).value === (right as InteractionState["form"]).value &&
        (left as InteractionState["form"]).result === (right as InteractionState["form"]).result
      );
    case "js":
      return (
        (left as InteractionState["js"]).expanded === (right as InteractionState["js"]).expanded &&
        (left as InteractionState["js"]).result === (right as InteractionState["js"]).result
      );
  }
}
