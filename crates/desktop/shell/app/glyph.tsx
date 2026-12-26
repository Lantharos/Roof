import { symbol, type Color } from "@lantharos/adler";

import { palette } from "../../../../app/look/palette.ts";

export function Glyph(props: { name: string; size?: number; tint?: Color }) {
  const size = props.size ?? 16;
  return <image style={{ width: size, height: size, shrink: 0 }} src={props.name.startsWith("/") ? props.name : symbol(props.name)} fit="contain" tint={props.tint ?? palette.ink} />;
}
