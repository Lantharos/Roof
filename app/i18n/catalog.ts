import { FluentBundle, FluentResource, type FluentVariable } from "@fluent/bundle";

import { pseudolocalize } from "./pseudo.ts";

export type Args = Record<string, FluentVariable>;

const PSEUDO = "en-XA";
const ENTRY = /^(-?[a-zA-Z][\w-]*) *=/gm;
const REFERENCE = /\{\s*(-?[a-zA-Z][\w-]*)(?:\.[\w-]+)?\s*\}/g;

function entries(source: string): Map<string, number> {
  const starts = new Map<string, number>();
  for (const match of source.matchAll(ENTRY)) starts.set(match[1]!, match.index);
  return starts;
}

function entryAt(source: string, start: number): string {
  ENTRY.lastIndex = start + 1;
  const next = ENTRY.exec(source);
  return source.slice(start, next?.index ?? source.length);
}

class Messages {
  private readonly bundle: FluentBundle;
  private readonly unparsed: Map<string, number>;

  constructor(
    language: string,
    private readonly source: string,
  ) {
    const pseudo = language === PSEUDO;
    this.bundle = new FluentBundle(pseudo ? "en" : language, { useIsolating: false, transform: pseudo ? pseudolocalize : undefined });
    this.unparsed = entries(source);
  }

  private parse(id: string) {
    const start = this.unparsed.get(id);
    if (start === undefined) return;
    this.unparsed.delete(id);
    const entry = entryAt(this.source, start);
    for (const [, reference] of entry.matchAll(REFERENCE)) this.parse(reference!);
    this.bundle.addResource(new FluentResource(entry));
  }

  format(id: string, args?: Args): string | undefined {
    const [name, attribute] = id.split(".") as [string, string | undefined];
    this.parse(name);
    const message = this.bundle.getMessage(name);
    const pattern = attribute ? message?.attributes[attribute] : message?.value;
    return pattern ? this.bundle.formatPattern(pattern, args, []) : undefined;
  }
}

export class Catalog {
  private readonly own: Messages;
  private readonly english: Messages | null;

  constructor(language: string, messages: string, english: string | null) {
    this.own = new Messages(language, messages);
    this.english = english === null ? null : new Messages("en", english);
  }

  format(id: string, args?: Args): string {
    return this.own.format(id, args) ?? this.english?.format(id, args) ?? id;
  }
}
