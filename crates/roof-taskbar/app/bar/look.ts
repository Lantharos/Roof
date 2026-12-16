import { scheme, type Color, type Style } from "@lantharos/adler";

import { palette } from "../../../../app/palette.ts";
import type { TaskbarSettings } from "../feeds.ts";

const SOLID: Color = { light: "#f3f3f5", dark: "#1b1b1f" };
const BLACK = "#000000";

export function surfaceOf(settings: TaskbarSettings): Style {
  switch (settings.look) {
    case "glass":
      return settings.pureBlack && scheme() === "dark" ? { background: BLACK } : { glass: true, background: palette.glass };
    case "solid":
      return { background: SOLID };
    case "accent":
      return { glass: true, background: palette["fill-12"] };
    case "transparent":
      return {};
  }
}
