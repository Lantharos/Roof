import { effects } from './graphics/effects.ts';
import { weather } from './services/weather.ts';
import { wallpaper } from './visuals/wallpaper.ts';
import { audioLevels, sounds, lockedSounds, inputSounds } from './services/sound.ts';
import { media } from './services/media.ts';
import { calendar, search } from './services/organizer.ts';
import { notifications, doNotDisturb } from './services/notices.ts';
import type { Capabilities, Capability } from '@luft/extension-api';
import type { ApiContext } from '../api/v1/core/context.ts';
import { appearance } from './appearance.ts';
import { fileActions } from './services/file-actions.ts';
import { clipboard, typing } from './controls/input.ts';
import { network } from './services/network.ts';
import { location } from './services/location.ts';
import { widgets } from './widgets/placed.ts';
import { taskbar, shortcuts, quickSettings, popups } from './controls/controls.ts';
import { files } from './services/files.ts';
import { observe, state, watch } from './state.ts';
import type { Desktop } from './desktop.ts';

type Key = Exclude<Capability, 'helper'>;
const providers: { [K in Key]: (context: ApiContext) => Capabilities[K] } = {
  clipboard, typing, network, location, 'file-actions': fileActions,
  'screen-effects': effects, 'audio-levels': audioLevels, weather, wallpaper, sounds, 'locked-sounds': lockedSounds, 'input-sounds': inputSounds,
  media, calendar, search, notifications, 'do-not-disturb': doNotDisturb, taskbar, shortcuts, popups, 'quick-settings': quickSettings,
  calls(context) {
    return {
      get microphone() { return state().privacy.includes('microphone'); },
      get camera() { return state().privacy.includes('camera'); },
      get active() { return this.microphone || this.camera; },
      onChanged: observe(context, ['privacy'], s => s.privacy),
    };
  },
};

export const desktop: Desktop = {
  get active() { return state().active; },
  watch: changed => watch(['active'], changed),
  services(context) {
    return {
      ...files(context),
      widgets: widgets(context),
      desktop: {
        get wallpaperVisible() { return state().wallpaperVisible; },
        onChanged: observe(context, ['wallpaperVisible'], s => s.wallpaperVisible),
      },
      power: {
        get onBattery() { return state().onBattery; },
        get saving() { return state().saving; },
        onChanged: observe(context, ['onBattery', 'saving'], s => [s.onBattery, s.saving]),
      },
      appearance: appearance(context),
    };
  },
  capability(name, context) {
    return providers[name](context);
  },
};
