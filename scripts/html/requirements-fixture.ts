import { createHash } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const hash = "75a2a855c10c368b6aa6b5ba8f82259d882e9797cda345acc394ee3405474f61";
const name = "anonymized-requirements.html";
export const fixtureDirectory = path.join(root, "tests/fixtures/html");
export const requirementsInput = path.join(fixtureDirectory, name);

export function requirementsSource(): Buffer {
  const folder = path.join(root, "tests/fixtures/requirements");
  const parts = fs.readdirSync(folder).sort();
  const bytes = Buffer.concat(parts.map((part) => fs.readFileSync(path.join(folder, part))));
  if (createHash("sha256").update(bytes).digest("hex") !== hash) {
    throw new Error("requirements input does not match the pinned HTML");
  }
  return bytes;
}

// WHY: Chrome と Rust の両方に同一の実ファイルを渡す。並行実行時も書き込み途中の内容は公開しない。
export function requirementsPath(): string {
  const bytes = requirementsSource();
  const dir = path.join(root, "tmp/html-fixtures", hash);
  const target = path.join(dir, name);
  fs.mkdirSync(dir, { recursive: true });
  if (!fs.existsSync(target)) installFixture(dir, bytes, target);
  if (!fs.lstatSync(target).isFile() || !bytes.equals(fs.readFileSync(target))) {
    throw new Error("materialized requirements fixture differs from source");
  }
  return target;
}

function installFixture(dir: string, bytes: Buffer, target: string) {
  const temporary = fs.mkdtempSync(path.join(dir, "assemble-"));
  const file = path.join(temporary, name);
  try {
    fs.writeFileSync(file, bytes, { flag: "wx" });
    try {
      fs.linkSync(file, target);
    } catch (error) {
      if (!(error instanceof Error && "code" in error && error.code === "EEXIST")) throw error;
    }
  } finally {
    fs.rmSync(file, { force: true });
    fs.rmdirSync(temporary);
  }
}
