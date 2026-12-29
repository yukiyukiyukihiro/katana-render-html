const SHELL_WORD_PATTERN = /"[^"\n]*"|'[^'\n]*'|[^\s;|&<>]+/g;

export function shellWords(command: string): string[] {
  return (command.match(SHELL_WORD_PATTERN) ?? []).map((word) =>
    /^["']/.test(word) ? word.slice(1, -1) : word,
  );
}

function playwrightTestRunnerFiles(words: string[]): string[] | undefined {
  if (
    words.length !== 5 ||
    words[0] !== "node" ||
    words[1] !== "node_modules/playwright/cli.js" ||
    words[2] !== "test" ||
    words[3] !== "--config" ||
    words[4] !== "scripts/html/playwright.config.ts"
  )
    return undefined;
  return [
    "scripts/html/playwright.config.ts",
    "scripts/html/feature-catalog_test.ts",
    "scripts/html/chrome_badge_metrics_test.ts",
    "scripts/html/writing_mode_geometry_browser_test.ts",
    "scripts/html/reference-capture_browser_test.ts",
  ];
}

export { playwrightTestRunnerFiles, SHELL_WORD_PATTERN };
