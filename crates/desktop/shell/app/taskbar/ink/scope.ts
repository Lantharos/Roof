import { withScheme, type Scheme, type Style } from "@lantharos/adler";

import type { Edge } from "../frame/model.ts";
import { halosOf, taskbarInk, type Halo } from "./ink.ts";

export const withInk = <T>(edge: Edge, render: () => T) => withScheme(() => taskbarInk(edge).ink, render);
export const withSurface = <T>(edge: Edge, render: () => T) => withScheme(() => taskbarInk(edge).surface, render);

function shadows(halo: Halo, ink: Scheme): Style {
  const shown = halosOf(halo, ink);
  return shown ? { textShadow: shown.text, iconShadow: shown.icon } : {};
}

export const barHalo = (edge: Edge) => shadows(taskbarInk(edge).halo, taskbarInk(edge).ink);
export const statusHalo = (edge: Edge) => shadows(taskbarInk(edge).status, taskbarInk(edge).ink);
