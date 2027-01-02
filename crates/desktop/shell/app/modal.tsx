import type { Accessor, Child, Key } from "@lantharos/adler";
import type { LayerPlace } from "@lantharos/adler/shell";

const WHOLE: LayerPlace = { level: "overlay", anchor: ["top", "right", "bottom", "left"], width: 0, height: 0, exclusiveZone: -1, input: false };

export interface Area {
  x: number;
  y: number;
  width: number;
  height: number;
}

interface ModalProps {
  output?: number;
  /** What it opens over the middle of, or the whole display. */
  over?: Area;
  open: Accessor<boolean>;
  dim?: boolean;
  onKey: (key: Key) => void;
  onClose: () => void;
  children: Child;
}

export function areaPlace(output: number, area: Area): LayerPlace {
  return {
    output, level: "overlay", anchor: ["top", "left"], margin: [area.y, 0, 0, area.x],
    width: Math.max(1, area.width), height: Math.max(1, area.height), exclusiveZone: -1, input: false,
  };
}

export function Modal(props: ModalProps) {
  const place = props.over ? areaPlace(props.output!, props.over) : { ...WHOLE, output: props.output };
  return <layer class="relative w-full h-full" place={place}>
    {props.dim && <view class="absolute inset-0 bg-scrim starting:opacity-0 ease-smooth" style={() => ({ opacity: props.open() ? 1 : 0 })} />}
    <popup side="center" fluid={props.open} onKey={props.onKey} onClose={props.onClose}>{props.children}</popup>
  </layer>;
}
