import type { Basics, ChooseOptions, PickOptions, SaveOptions } from '@luft/extension-api';
import { realPath } from '../../api/v1/core/confined.ts';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { call, subscribe, typed, type Typed } from '../../platform/dbus.ts';
import { request, sync } from '../../platform/native.ts';
import { writeText } from '../../platform/files.ts';

const portal = 'org.freedesktop.portal.Desktop';
const root = '/org/freedesktop/portal/desktop';
let sequence = 0;

async function choose(context: ApiContext, title: string, options: Record<string, Typed>, save = false): Promise<string[]> {
  if (!context.gestures.recent) throw new Error('file selection needs a user gesture');
  const token = 'roof_' + ++sequence;
  const path = root + '/request/' + sync<string>('busName').slice(1).replaceAll('.', '_') + '/' + token;
  const response = Promise.withResolvers<string[]>();
  const unsubscribe = subscribe('session', { sender: portal, interface: 'org.freedesktop.portal.Request', member: 'Response', path }, ({ args }) => {
    const [status, result] = args as [number, { uris: string[] }];
    response.resolve(status === 0 ? result.uris : []);
  });
  const dialog = context.scope.disposable(() => { unsubscribe(); response.resolve([]); });
  try {
    await call('session', portal, root, 'org.freedesktop.portal.FileChooser', save ? 'SaveFile' : 'OpenFile', 'ssa{sv}',
      ['', title, { ...options, modal: typed('b', true), handle_token: typed('s', token) }]);
    return (await response.promise).filter(uri => uri.startsWith('file:///')).map(uri => realPath(decodeURIComponent(uri.slice(7))));
  } finally {
    dialog.dispose();
  }
}

const types = {
  images: ['image/png', 'image/webp', 'image/svg+xml', 'image/gif', 'image/jpeg'],
  sounds: ['audio/ogg', 'audio/flac', 'audio/x-wav', 'audio/wav', 'audio/mpeg'],
  calendars: ['text/calendar'],
  text: ['text/plain', 'application/json', 'application/toml'],
};

export function files(context: ApiContext): Pick<Basics, 'pickFiles' | 'chooseFiles' | 'saveFile'> {
  return {
    async chooseFiles({ title, multiple, folder }: ChooseOptions) {
      const paths = await choose(context, title, { multiple: typed('b', !!multiple), directory: typed('b', !!folder) });
      for (const path of paths) context.chosen.add(path);
      return paths;
    },
    async pickFiles({ title, multiple, kind }: PickOptions) {
      const paths = await choose(context, title, { multiple: typed('b', !!multiple), ...kind === 'folder'
        ? { directory: typed('b', true) }
        : { filters: typed('a(sa(us))', [[title, types[kind].map(type => [1, type])]]) } });
      return request<string[]>('pick', [paths, context.dataPath, kind]);
    },
    async saveFile({ title, name, text }: SaveOptions) {
      const [path] = await choose(context, title, { current_name: typed('s', name) }, true);
      if (!path) return false;
      await writeText(path, text);
      return true;
    },
  };
}
