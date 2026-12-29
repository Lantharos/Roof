import { tw } from "@lantharos/adler";

import type { Slot } from "../dock/dock.tsx";
import { focusable } from "./focus.ts";

const lit = tw("absolute inset-0 bg-focus");
const litCircle = tw("absolute inset-0 rounded-full bg-focus");

interface KeyStopProps {
  slot: Slot;
  name: string;
  round?: boolean;
  order: () => number[];
  activate: () => void;
}

export function KeyStop({ slot, name, round, order, activate }: KeyStopProps) {
  const focused = focusable({
    id: `${slot.output}:${name}`,
    output: slot.output,
    edge: slot.edge,
    get order() {
      return [...slot.order, ...order()];
    },
    activate,
  });
  return () => focused() && <view style={round ? litCircle : { ...lit, radius: slot.metrics.buttonRadius }} />;
}
