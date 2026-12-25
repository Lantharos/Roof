import type { Style } from "@lantharos/adler";

import type { Picture } from "./feeds.ts";
import type { Rect } from "./markup/state.ts";
import { pointerOn } from "./state.ts";

const at = ({ x, y, width, height }: Rect): Style => ({ position: "absolute", inset: [y, null, null, x], width, height });

export function Shot(props: { of: () => Picture | undefined; place: () => Rect }) {
  return [
    <image style={() => at(props.place())} src={() => props.of()?.picture ?? ""} fit="cover" />,
    () => {
      const shot = props.of();
      const pointer = pointerOn(shot);
      if (!shot || !pointer) return null;
      const style = () => {
        const place = props.place();
        const scale = place.width / shot.width;
        return at({ x: place.x + pointer.x * scale, y: place.y + pointer.y * scale, width: pointer.width * scale, height: pointer.height * scale });
      };
      return <image style={style} src={pointer.picture} fit="cover" />;
    },
  ];
}
