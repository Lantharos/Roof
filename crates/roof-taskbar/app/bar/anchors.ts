import { createMemo, createSignal } from "@lantharos/adler";

import { primaryOutput, shownOutputs } from "./screens.ts";

const [chosen, setChosen] = createSignal<number | null>(null);

export const panelOutput = createMemo(() => {
  const id = chosen();
  return shownOutputs().some((output) => output.id === id) ? id : primaryOutput()?.id;
});

export const usePanelsOn = setChosen;
