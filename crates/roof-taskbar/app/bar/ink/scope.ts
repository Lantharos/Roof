import { withScheme, type Style } from "@lantharos/adler";

import { halosOf, taskbarInk, type Halo } from "./ink.ts";

export const withInk = <T>(render: () => T) => withScheme(() => taskbarInk().ink, render);
export const withSurface = <T>(render: () => T) => withScheme(() => taskbarInk().surface, render);

function shadows(halo: Halo): Style {
  const shown = halosOf(halo, taskbarInk().ink);
  return shown ? { textShadow: shown.text, iconShadow: shown.icon } : {};
}

export const barHalo = () => shadows(taskbarInk().halo);
export const statusHalo = () => shadows(taskbarInk().status);
