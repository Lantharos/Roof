import { highContrast, scheme, type Color, type Style } from "@lantharos/adler";

import { accent } from "../../../../../../app/look/accent.ts";
import { palette } from "../../../../../../app/look/palette.ts";
import type { TaskbarSettings } from "../../feeds.ts";
import type { Edge } from "../frame/model.ts";
import { taskbarInk } from "../ink/ink.ts";

const BLACK = "#000000";
export const OUTLINE: Color = { light: "#8080804d", dark: "#8080804d", lightContrast: "#00000099", darkContrast: "#ffffff99" };

export function surfaceOf(settings: TaskbarSettings, edge: Edge, outlined: boolean): Style {
  const glass: Style = { glass: true, glassScheme: taskbarInk().surface, ...(outlined ? { borderWidth: 1, borderColor: OUTLINE } : {}) };
  switch (highContrast() ? "solid" : settings.look) {
    case "glass":
      return settings.pureBlack && scheme() === "dark" ? { background: BLACK } : { ...glass, background: taskbarInk().backing ?? palette.glass };
    case "solid":
      return { background: accent.solidTaskbar, ...(outlined && highContrast() ? { borderWidth: 1, borderColor: OUTLINE } : {}) };
    case "accent":
      return { ...glass, background: accent.taskbar };
    case "gradient-blur":
      return { glass: true, glassFade: edge };
    case "transparent":
      return {};
  }
}
