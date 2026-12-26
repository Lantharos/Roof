import { tone, type Color } from "@lantharos/adler";

import { palette } from "../look/palette.ts";

export interface Battery {
  present: boolean;
  percent: number;
  charging: boolean;
  state: number;
  seconds: number;
  peripherals: { id: string; name: string; kind: number; percent: number; state: number }[];
}

const SIZE = 16;
const LOW = 20;
const OUTLINE_ALPHA = 0.55;
const CHARGING: Color = { light: "#1f8f4e", dark: "#30c46c" };
const WARNING: Color = { light: "#9c6e03", dark: "#cd9309" };
const BOLT: [number, number][] = [[0.68, 0], [0.04, 0.57], [0.46, 0.57], [0.32, 1], [0.96, 0.43], [0.54, 0.43]];

const bodyHeight = SIZE * 0.75;
const body = { x: 0, y: (SIZE - bodyHeight) / 2, width: SIZE * 1.5, height: bodyHeight };
const radius = bodyHeight * 0.3;
const nubHeight = bodyHeight * 0.4;
const nub = { x: body.width + SIZE * 0.06, y: (SIZE - nubHeight) / 2, width: SIZE * 0.1, height: nubHeight };
const boltHeight = bodyHeight * 0.86;
const boltWidth = boltHeight * 0.62;
const bolt = { x: (body.width - boltWidth) / 2, y: (SIZE - boltHeight) / 2, width: boltWidth, height: boltHeight };
const inset = 2;
const inner = { x: inset, y: body.y + inset, width: body.width - inset * 2, height: body.height - inset * 2 };

export const BATTERY_WIDTH = Math.ceil(nub.x + nub.width);

function boltPath(): string {
  return BOLT.map(([x, y], index) => `${index ? "L" : "M"}${bolt.x + x * bolt.width} ${bolt.y + y * bolt.height}`).join("") + "Z";
}

export function batterySvg(state: Battery): string {
  const charging = state.charging;
  const ink = tone(palette.ink).slice(0, 7);
  const fill = tone(charging ? CHARGING : state.percent <= LOW ? WARNING : palette.ink);
  const level = Math.round(Math.min(inner.width, Math.max(2, (inner.width * state.percent) / 100)) * 2) / 2;
  const innerRadius = Math.max(radius - inset, 1);
  const cut = charging ? `<path d="${boltPath()}" fill="#000" stroke="#000" stroke-width="2" stroke-linejoin="round"/>` : "";
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${BATTERY_WIDTH}" height="${SIZE}" viewBox="0 0 ${BATTERY_WIDTH} ${SIZE}">
<defs><clipPath id="inner"><rect x="${inner.x}" y="${inner.y}" width="${inner.width}" height="${inner.height}" rx="${innerRadius}"/></clipPath>
<mask id="cut"><rect width="100%" height="100%" fill="#fff"/>${cut}</mask></defs>
<rect x="0.5" y="${body.y + 0.5}" width="${body.width - 1}" height="${body.height - 1}" rx="${radius - 0.5}" fill="none" stroke="${ink}" stroke-opacity="${OUTLINE_ALPHA}"/>
<rect x="${inner.x}" y="${inner.y}" width="${level}" height="${inner.height}" fill="${fill}" clip-path="url(#inner)" mask="url(#cut)"/>
${charging ? `<path d="${boltPath()}" fill="${ink}"/>` : ""}
<path d="M${nub.x} ${nub.y}h${nub.width / 2}a${nub.width / 2} ${nub.width / 2} 0 0 1 ${nub.width / 2} ${nub.width / 2}v${nub.height - nub.width}a${nub.width / 2} ${nub.width / 2} 0 0 1 -${nub.width / 2} ${nub.width / 2}h-${nub.width / 2}Z" fill="${ink}" fill-opacity="${OUTLINE_ALPHA}"/>
</svg>`;
}
