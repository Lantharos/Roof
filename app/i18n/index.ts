import { createEffect, createMemo, feed, setAppLanguage } from "@lantharos/adler";

import { type Args, Catalog } from "./catalog.ts";

export type { Args };

interface Locale {
  language: string;
  formats: string;
  messages: string;
  english: string | null;
}

const locale = feed<Locale>("locale") as () => Locale;
const catalog = createMemo(() => {
  const { language, messages, english } = locale();
  return new Catalog(language, messages, english);
});

createEffect(() => setAppLanguage(locale().language));

export const t = (id: string, args?: Args): string => catalog().format(id, args);

export const language = (): string => locale().language;

export const formats = (): string => locale().formats;
