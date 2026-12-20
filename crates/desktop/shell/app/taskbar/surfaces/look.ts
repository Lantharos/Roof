import { scheme, type Style } from "@lantharos/adler";

import { accent } from "../../../../../../app/accent.ts";
import { palette } from "../../../../../../app/palette.ts";
import type { TaskbarSettings } from "../../feeds.ts";
import type { Edge } from "../frame/model.ts";
import { taskbarInk } from "../ink/ink.ts";

const BLACK = "#000000";
export const OUTLINE = "#8080804d";

export function surfaceOf(settings: TaskbarSettings, edge: Edge, outlined: boolean): Style {
  const glass: Style = { glass: true, glassScheme: taskbarInk().surface, ...(outlined ? { borderWidth: 1, borderColor: OUTLINE } : {}) };
  switch (settings.look) {
    case "glass":
      return settings.pureBlack && scheme() === "dark" ? { background: BLACK } : { ...glass, background: taskbarInk().backing ?? palette.glass };
    case "solid":
      return { background: accent.solidTaskbar };
    case "accent":
      return { ...glass, background: accent.taskbar };
    case "gradient-blur":
      return { glass: true, glassFade: edge };
    case "transparent":
      return {};
  }
}
