import { highContrast, scheme, type Color, type Style } from "@lantharos/adler";

import { accent } from "../../../../../../app/look/accent.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import type { Bar } from "../frame/layout.ts";
import { FADE } from "../frame/model.ts";
import { taskbarInk } from "../ink/ink.ts";

const BLACK = "#000000";
export const OUTLINE: Color = { light: "#8080804d", dark: "#8080804d", lightContrast: "#00000099", darkContrast: "#ffffff99" };

export function surfaceOf({ edge, look, pureBlack, touch }: Bar, outlined: boolean): Style {
  const ink = taskbarInk(edge);
  const glass: Style = { glass: true, glassScheme: ink.surface, ...(outlined ? { borderWidth: 1, borderColor: OUTLINE } : {}) };
  switch (highContrast() ? "solid" : look) {
    case "glass":
      return pureBlack && scheme() === "dark" ? { background: BLACK } : { ...glass, background: ink.backing ?? palette.glass };
    case "solid":
      return { background: accent.solidTaskbar, ...(outlined && highContrast() ? { borderWidth: 1, borderColor: OUTLINE } : {}) };
    case "accent":
      return { ...glass, background: accent.taskbar };
    case "gradient":
      return touch ? { background: FADE } : {};
    case "transparent":
      return {};
  }
}
