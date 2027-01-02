import { createMemo, type Accessor } from "@lantharos/adler";
import { activateInputSource, inputSources, type InputSource } from "@lantharos/adler/shell";

import { language as shownLanguage } from "../i18n/index.ts";
import type { MenuEntry } from "../menu/entries.ts";

const SUBSCRIPT_ONE = 0x2081;

let names: { language: string; table: Intl.DisplayNames } | undefined;

function languageNames(): Intl.DisplayNames {
  const language = shownLanguage();
  if (names?.language !== language) names = { language, table: new Intl.DisplayNames(language, { type: "language" }) };
  return names.table;
}

export interface LayoutName {
  layout: string;
  name: string;
  short: string;
}

export interface Source {
  index: number;
  key: string;
  type: InputSource["type"];
  id: string;
  name: string;
  short: string;
}

export function sourceKey(type: string, id: string): string {
  return `${type}:${id}`;
}

function spokenLanguage(code: string | undefined): string | undefined {
  const tag = code?.replace("_", "-");
  return tag ? languageNames().of(tag) : undefined;
}

function described(source: InputSource, names: LayoutName[] | undefined): Pick<Source, "name" | "short"> {
  if (source.type === "xkb") {
    const named = names?.find((candidate) => candidate.layout === source.id);
    return { name: named?.name ?? source.id, short: named?.short ?? source.id.split("+")[0]!.toUpperCase() };
  }
  const spoken = spokenLanguage(source.language);
  const name = source.name ?? source.id;
  return {
    name: spoken ? `${spoken} (${name})` : name,
    short: source.symbol || source.language?.split("_")[0]!.toUpperCase() || source.id,
  };
}

export function listed(names: LayoutName[] | undefined, layoutsOnly = false): Source[] {
  const sources = (inputSources()?.sources ?? [])
    .map((source, index) => ({ source, index }))
    .filter(({ source }) => source.type === "xkb" || source.name !== undefined)
    .map(({ source, index }) => ({
      index,
      key: sourceKey(source.type, source.id),
      type: source.type,
      id: source.id,
      ...described(source, names),
    }));
  const shorts = sources.map((source) => source.short);
  sources.forEach((source, at) => {
    const same = sources.filter((_, other) => shorts[other] === shorts[at]);
    if (same.length > 1) source.short += String.fromCodePoint(SUBSCRIPT_ONE + same.indexOf(source));
  });
  return layoutsOnly ? sources.filter((source) => source.type === "xkb") : sources;
}

export function switchable(names: Accessor<LayoutName[] | undefined>, layoutsOnly = false): Accessor<boolean> {
  return createMemo(() => listed(names(), layoutsOnly).length > 1);
}

export function current(names: LayoutName[] | undefined): Source | undefined {
  const index = inputSources()?.current;
  return listed(names).find((source) => source.index === index);
}

export function cycle(step: number, layoutsOnly = false) {
  const sources = listed(undefined, layoutsOnly);
  if (sources.length < 2) return;
  const at = sources.findIndex((source) => source.index === inputSources()?.current);
  activateInputSource(sources[(at + step + sources.length) % sources.length]!.index);
}

export function layoutEntries(names: LayoutName[] | undefined, layoutsOnly = false): MenuEntry[] {
  const active = inputSources()?.current;
  return listed(names, layoutsOnly).map((source) => ({
    label: source.name,
    detail: source.short,
    checked: source.index === active,
    run: () => activateInputSource(source.index),
  }));
}
