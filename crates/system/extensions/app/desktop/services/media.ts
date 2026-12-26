import type { Media, MediaPlayer } from '@luft/extension-api';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { call, property } from '../../platform/dbus.ts';
import { observe, register, state, quickAction } from '../state.ts';

const path = '/org/mpris/MediaPlayer2';
const root = 'org.mpris.MediaPlayer2';
const player = root + '.Player';

export interface Playing {
  track: string | null; bus: string; app: string; identity: string; title: string; artists: string; album: string; cover: string | null;
  playing: boolean; length: number; next: boolean; previous: boolean; seek: boolean;
}

function remote(info: Playing): MediaPlayer {
  const send = (method: string, signature = '', args: unknown[] = []) =>
    void call('session', info.bus, path, method === 'Raise' ? root : player, method, signature, args).catch(console.warn);
  const position = async () => (await property<number>('session', info.bus, path, player, 'Position')) / 1e6;
  return {
    id: info.bus, app: info.app || null, appName: info.identity, title: info.title, artist: info.artists,
    album: info.album, artwork: info.cover, playing: info.playing, length: info.length / 1e6,
    canGoNext: info.next, canGoPrevious: info.previous, canSeek: info.seek,
    position,
    seek: seconds => info.track ? send("SetPosition", "ox", [info.track, Math.round(seconds * 1e6)]) : void position().then(now => send('Seek', 'x', [Math.round((seconds - now) * 1e6)]), console.warn),
    playPause: () => send('PlayPause'), next: () => send('Next'), previous: () => send('Previous'), raise: () => send('Raise'),
  };
}

export function media(context: ApiContext): Media {
  register(context, 'media', () => ({}), () => {});
  const sink = () => state().audio?.outputs.find(item => item.name === state().audio?.output);
  return {
    get players() { return state().players.map(remote); },
    get player() { const players = this.players; return players.find(item => item.playing) ?? players.at(-1) ?? null; },
    onChanged: observe(context, ['players'], s => s.players),
    output: {
      get volume() { return Math.min(1, (sink()?.percent ?? 0) / 100); },
      set volume(volume) { if (sink()) quickAction('volume', { name: sink()!.name, percent: Math.max(0, Math.min(1, volume)) * 100 }); },
      get muted() { return sink()?.muted ?? true; },
      set muted(on) { if (sink()) quickAction('mute', { name: sink()!.name, on }); },
      get devices() { return (state().audio?.outputs ?? []).map(device => ({
        id: device.name, name: device.description, active: device.name === state().audio?.output, detail: null,
      })); },
      choose(name) { if (this.devices.some(device => device.id === name)) quickAction('default', { name }); },
      onChanged: observe(context, ['audio'], s => s.audio),
    },
  };
}
