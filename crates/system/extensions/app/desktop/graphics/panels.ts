import type { EffectSurface, Rect, SurfaceDisplay } from '@luft/extension-api';
import { state } from '../state.ts';

export function panelsOn(screen: SurfaceDisplay, surfaces: readonly EffectSurface[]) {
  const panels = (screen as SurfaceDisplay & { panels: Rect[] }).panels;
  const subjects = surfaces.includes('taskbar') ? [...screen.taskbar] : [];
  for (const { kind, output, width, height, radius } of state().panels) {
    if (output !== screen.id || !surfaces.includes(kind)) continue;
    const box = panels.find(rect => Math.abs(width - rect.width) <= 1 && Math.abs(height - rect.height) <= 1);
    if (!box) continue;
    subjects.push({ ...box, id: kind, radii: [radius, radius, radius, radius] });
  }
  return subjects;
}
