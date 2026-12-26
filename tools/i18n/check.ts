import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { Junk, Message, parse, Term, type Entry, type Pattern } from "@fluent/syntax";

import { hardCoded } from "./strings.ts";

const ROOT = join(import.meta.dir, "../..");
const LOCALES = join(ROOT, "locales");
const SHARED: Record<string, string[]> = { app: ["shell"], "app/sign-in": ["sign-in", "shell"] };
const SOURCE_FILE = /\.(ts|tsx|rs)$/;
const LOCALIZER = /localizer!\(\s*"[^"]*",\s*\[([^\]]*)\]/;
const ID = `([a-z][a-z0-9-]*)(?:\\.[a-z][a-z0-9-]*)?`;
const REFERENCES = [new RegExp(`(?<![\\w.$])t\\(\\s*["'\`]${ID}["'\`]`, "g"), new RegExp(`\\bt!\\(\\s*[\\w:]+\\s*,\\s*"${ID}"`, "g")];

const problems: string[] = [];
const path = (file: string) => relative(ROOT, file);

function walk(folder: string, skip = new Set<string>()): string[] {
  if (!existsSync(folder) || skip.has(folder)) return [];
  if (!statSync(folder).isDirectory()) return SOURCE_FILE.test(folder) && !folder.endsWith(".test.ts") ? [folder] : [];
  return readdirSync(folder).flatMap((name) => (name === "node_modules" ? [] : walk(join(folder, name), skip)));
}

function entries(file: string): (Message | Term)[] {
  const body = parse(readFileSync(file, "utf8"), { withSpans: false }).body;
  for (const entry of body as Entry[]) if (entry instanceof Junk) problems.push(`${path(file)}: can't be parsed near "${entry.content.trim().split("\n")[0]}"`);
  return body.filter((entry): entry is Message | Term => entry instanceof Message || entry instanceof Term);
}

const idOf = (entry: Message | Term) => (entry instanceof Term ? `-${entry.id.name}` : entry.id.name);

function variables(pattern: Pattern | null, found = new Set<string>()): Set<string> {
  JSON.stringify(pattern, (_, value) => {
    if (value?.type === "VariableReference") found.add(value.id.name);
    return value;
  });
  return found;
}

const fileNames = readdirSync(join(LOCALES, "en")).map((name) => name.replace(/\.ftl$/, ""));
const english = new Map<string, Map<string, Message | Term>>();
const owner = new Map<string, string>();
for (const name of fileNames) {
  const messages = new Map<string, Message | Term>();
  for (const entry of entries(join(LOCALES, "en", `${name}.ftl`))) {
    const id = idOf(entry);
    if (owner.has(id)) problems.push(`locales/en/${name}.ftl: ${id} is also defined in ${owner.get(id)}.ftl`);
    owner.set(id, name);
    messages.set(id, entry);
  }
  english.set(name, messages);
}

for (const locale of readdirSync(LOCALES).filter((locale) => locale !== "en")) {
  for (const name of fileNames) {
    const file = join(LOCALES, locale, `${name}.ftl`);
    if (!existsSync(file)) {
      problems.push(`${path(file)} is missing`);
      continue;
    }
    for (const entry of entries(file)) {
      const original = english.get(name)!.get(idOf(entry));
      if (!original) {
        problems.push(`${path(file)}: ${idOf(entry)} isn't in the English file`);
        continue;
      }
      const known = variables(original.value);
      for (const attribute of original.attributes) variables(attribute.value, known);
      for (const variable of variables(entry.value)) if (!known.has(variable)) problems.push(`${path(file)}: ${idOf(entry)} uses $${variable}, which English doesn't have`);
    }
  }
}

function crates(folder: string): string[] {
  if (existsSync(join(folder, "Cargo.toml"))) return [folder];
  return readdirSync(folder).flatMap((name) => (statSync(join(folder, name)).isDirectory() ? crates(join(folder, name)) : []));
}

const parts = crates(join(ROOT, "crates")).map((crate) => {
  const sources = walk(crate);
  const roots = ["main.rs", "lib.rs"].map((name) => join(crate, "src", name)).filter(existsSync);
  const declared = roots.map((root) => readFileSync(root, "utf8").match(LOCALIZER)?.[1]).find(Boolean);
  const files = declared ? [...declared.matchAll(/"([^"]+)"/g)].map((match) => match[1]!) : [];
  return { sources, files };
});
const sharedFolders = new Set(Object.keys(SHARED).map((folder) => join(ROOT, folder)));
for (const [folder, files] of Object.entries(SHARED)) {
  const root = join(ROOT, folder);
  parts.push({ sources: walk(root, new Set([...sharedFolders].filter((other) => other !== root))), files });
}

const allowed = new Set(readFileSync(join(import.meta.dir, "allowed.txt"), "utf8").split("\n").filter(Boolean));
for (const { sources, files } of parts) {
  const visible = new Set(files.flatMap((name) => [...(english.get(name)?.keys() ?? [])]));
  for (const file of sources) {
    const content = readFileSync(file, "utf8");
    for (const pattern of REFERENCES) {
      for (const [, id] of content.matchAll(pattern)) {
        if (!visible.has(id!)) problems.push(`${path(file)}: ${id} has no English message in ${files.join(", ") || "any file this part loads"}`);
      }
    }
    for (const { line, text } of hardCoded(file, content)) {
      if (!allowed.has(`${path(file)}\t${text}`)) problems.push(`${path(file)}:${line}: "${text}" should come from a Fluent file`);
    }
  }
}

const everything = parts.flatMap(({ sources }) => sources.map((file) => readFileSync(file, "utf8"))).join("\n");
for (const [id, name] of owner) {
  if (!id.startsWith("-") && !new RegExp(`["'\`]${id}(?:\\.[a-z-]+)?["'\`]`).test(everything)) problems.push(`locales/en/${name}.ftl: ${id} isn't used`);
}

if (problems.length) {
  console.error(problems.join("\n"));
  console.error(`\n${problems.length} translation problems`);
  process.exit(1);
}
