import { current } from '../desktop/services/weather.ts';
import { fileMethods } from '../desktop/services/file-actions.ts';
import { event } from '../desktop/state.ts';
import type { SettingValue } from '@luft/extension-api';

import { after, command, serve } from '../platform/native.ts';
import type { ExtensionManager } from '../runtime/manager.ts';
import { listed } from './listing.ts';

const CHANGED_DELAY = 50;

type Method = (...args: never[]) => unknown;

export function serveExtensions(manager: ExtensionManager): void {
  const methods: Record<string, Method> = {
    ...fileMethods,
    desktop: event,
    lockWeather: async () => {
      const report = await current();
      if (!report) return null;
      const { temperature, sunrise, sunset, condition } = report;
      return { temperature, sunrise, sunset, condition };
    },
    list: () => manager.all.map(installed => listed(installed, manager)),
    enable: (id: string) => manager.enable(id),
    disable: (id: string) => manager.disable(id),
    reload: (id: string) => manager.reload(id),
    remove: (id: string) => manager.remove(id),
    setSetting: (id: string, key: string, value: SettingValue) => manager.setSetting(id, key, value),
    setShortcut: (id: string, key: string, accelerators: string[] | null) => manager.setShortcut(id, key, accelerators),
    page: async (id: string) => await manager.instance(id)?.page.json() ?? '',
    act: (id: string, control: string, value: unknown) => {
      const instance = manager.instance(id);
      if (!instance?.running) throw new Error(`${id} isn't running`);
      instance.page.act(control, value);
    },
  };
  serve(async (id, { method, args }) => {
    try {
      const value = await (methods[method] as (...args: unknown[]) => unknown)(...args);
      command('answer', id, { value: value ?? null });
    } catch (error) {
      command('answer', id, { error: (error as Error).message });
    }
  });
  let queued = 0;
  manager.watch(() => {
    queued ||= after(CHANGED_DELAY, () => {
      queued = 0;
      command('emit', 0, { signal: 'ExtensionsChanged' });
    });
  });
  manager.watchPages(id => command('emit', 0, { signal: 'PageChanged', id }));
}
