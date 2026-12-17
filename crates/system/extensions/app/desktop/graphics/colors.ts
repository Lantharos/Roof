import type { EffectWindow } from '@luft/extension-api';

import { request } from '../../platform/native.ts';
import { state } from '../state.ts';

const none = [-1, -1, -1];
const known = new Map<string, number[]>();
const loading = new Map<string, Set<() => void>>();

export function appColor(window: EffectWindow, refresh: () => void): number[] {
  const { appId } = window;
  if (!appId) return none;
  const icon = state().apps.find(app => app.id === appId || app.id === appId.replace(/\.desktop$/, ''))?.icon;
  if (!icon) return none;
  const saved = known.get(icon);
  if (saved) return saved;
  let waiting = loading.get(icon);
  if (!waiting) {
    waiting = new Set();
    loading.set(icon, waiting);
    void request<number[] | null>('iconColor', icon).then(color => {
      loading.delete(icon);
      known.set(icon, color ?? none);
      if (color) for (const repaint of waiting!) repaint();
    });
  }
  waiting.add(refresh);
  return none;
}
