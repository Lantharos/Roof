import { createEffect, createMemo } from "@lantharos/adler";
import { inputSources, post } from "@lantharos/adler/shell";

import { field } from "./feeds.ts";
import { purposeName } from "./hints.ts";

export const group = createMemo(() => {
  const inputs = inputSources();
  const current = inputs?.sources[inputs.current];
  if (current?.type === "xkb") return current.id;
  return inputs?.sources.find((source) => source.type === "xkb")?.id ?? "us";
});

export function followLayout() {
  const purpose = createMemo(() => purposeName(field()?.purpose ?? 0));
  createEffect(() => post("layout", { group: group(), purpose: purpose() }));
}
