import { scheme, type Color, type Style } from "@lantharos/adler";

import { palette } from "../../../../../app/palette.ts";
import type { TaskbarSettings } from "../../feeds.ts";
import { taskbarInk } from "../ink/ink.ts";

const SOLID: Color = { light: "#f3f3f5", dark: "#1b1b1f" };
const BLACK = "#000000";
export const OUTLINE = "#8080804d";

export function surfaceOf(settings: TaskbarSettings, outlined: boolean): Style {
  const glass: Style = { glass: true, glassScheme: taskbarInk().surface, ...(outlined ? { borderWidth: 1, borderColor: OUTLINE } : {}) };
  switch (settings.look) {
    case "glass":
      return settings.pureBlack && scheme() === "dark" ? { background: BLACK } : { ...glass, background: taskbarInk().backing ?? palette.glass };
    case "solid":
      return { background: SOLID };
    case "accent":
      return { ...glass, background: palette["fill-12"] };
    case "transparent":
      return {};
  }
}
