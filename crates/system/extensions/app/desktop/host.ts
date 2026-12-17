import { effects } from './graphics/effects.ts';
import { weather } from './weather.ts';
import { wallpaper } from './visuals.ts';
import { audioLevels, sounds, lockedSounds, inputSounds } from './sound.ts';
import { media } from './media.ts';
import { calendar, search } from './organizer.ts';
import { notifications, doNotDisturb } from './notices.ts';
import type { Capabilities, Capability } from '@luft/extension-api';
import type { ApiContext } from '../api/v1/core/context.ts';
import { readKeys } from '../platform/dconf.ts';
import { widgets } from './widgets/placed.ts';
import { taskbar, shortcuts, quickSettings, popups } from './controls.ts';
import { files } from './files.ts';
import { observe, state, watch } from './state.ts';
import type { Desktop } from './desktop.ts';

type Key = Exclude<Capability, 'helper'>;
const providers: { [K in Key]?: (context: ApiContext) => Capabilities[K] } = {
  'screen-effects': effects, 'audio-levels': audioLevels, weather, wallpaper, sounds, 'locked-sounds': lockedSounds, 'input-sounds': inputSounds,
  media, calendar, search, notifications, 'do-not-disturb': doNotDisturb, taskbar, shortcuts, popups, 'quick-settings': quickSettings,
  calls(context) {
    return {
      get microphone() { return state().privacy.includes('microphone'); },
      get camera() { return state().privacy.includes('camera'); },
      get active() { return this.microphone || this.camera; },
      onChanged: observe(context, s => s.privacy),
    };
  },
};

const interfacePath = '/org/gnome/desktop/interface/';
const preference = <T>(name: string, standard: T) => readKeys<Record<string, T>>([interfacePath + name])[interfacePath + name] ?? standard;

export const desktop: Desktop = {
  get active() { return state().active; },
  watch,
  services(context) {
    return {
      ...files(context),
      widgets: widgets(context),
      desktop: {
        get wallpaperVisible() { return state().active && state().screens.length > 0; },
        onChanged: observe(context, s => [s.active, s.screens]),
      },
      power: {
        get onBattery() { return state().onBattery; },
        get saving() { return state().saving; },
        onChanged: observe(context, s => [s.onBattery, s.saving]),
      },
      appearance: {
        get accent() { return state().accent; },
        get wallpaperAccent() { return state().accent; },
        get dark() { return state().dark; },
        get colors() { return state().colors; },
        get font() { return preference('font-name', 'Sans').replace(/ \d+$/, ''); },
        get textScale() { return preference('text-scaling-factor', 1); },
        get squareCorners() { return state().squareCorners; },
        get reducedMotion() { return !preference('enable-animations', true); },
        onChanged: observe(context, s => [s.accent, s.dark, s.colors, s.squareCorners]),
      },
    };
  },
  capability(name, context) {
    const create = providers[name];
    if (!create) throw new Error(`missing desktop service: ${name}`);
    return create(context);
  },
};
