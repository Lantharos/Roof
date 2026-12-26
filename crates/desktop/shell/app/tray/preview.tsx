import type { Style } from "@lantharos/adler";

import { palette } from "../../../../../app/look/palette.ts";
import type { TrayIcon } from "../feeds.ts";

type Spot = [x: number, y: number, size: number];

const LAYOUTS: Spot[][] = [
  [[1, 1, 16]],
  [[0, 3, 12], [6, 3, 12]],
  [[0, 0, 10], [8, 0, 10], [4, 8, 10]],
  [[0, 0, 10], [8, 0, 10], [0, 8, 10], [8, 8, 10]],
];

function Glyph(props: { icon: TrayIcon; spot: Spot }) {
  const [x, y, size] = props.spot;
  const style: Style = { position: "absolute", inset: [y, null, null, x], width: size, height: size };
  return props.icon.symbolic ? (
    <image style={style} src={props.icon.src} fit="contain" tint={palette.ink} />
  ) : (
    <image style={style} src={props.icon.src} fit="contain" />
  );
}

export function Preview(props: { icons: () => TrayIcon[] }) {
  return (
    <view class="relative size-[18px]">
      {() => {
        const icons = props.icons().slice(0, LAYOUTS.length);
        return icons.map((icon, index) => <Glyph icon={icon} spot={LAYOUTS[icons.length - 1]![index]!} />);
      }}
    </view>
  );
}
