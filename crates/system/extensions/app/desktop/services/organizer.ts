import type { Calendar, CalendarEvent, CalendarInfo, Search, SearchResult } from '@luft/extension-api';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { call, subscribe } from '../../platform/dbus.ts';
import { resolveIcon } from '../controls/icon.ts';
import { register, refresh } from '../state.ts';

const name = 'com.lantharos.Calendar1';
const path = '/com/lantharos/Calendar1';
const shared = new Map<string, { info: CalendarInfo; events: CalendarEvent[] }>();
const listeners = new Set<() => void>();

type StoredEvent = CalendarEvent & Record<'repeat' | 'reminder' | 'access' | 'version', unknown>;

function changed(context: ApiContext) {
  refresh(context);
  for (const notify of [...listeners]) notify();
}

async function load<T>(method: string, args: number[] = []): Promise<T[]> {
  const [json] = await call<[string]>('session', name, path, name, method, args.length ? 'xx' : '', args);
  return JSON.parse(json) as T[];
}

async function calendars() {
  const local = await load<CalendarInfo & { shown: boolean }>('Calendars');
  return [
    ...local.filter(calendar => calendar.shown),
    ...Array.from(shared.values(), ({ info }) => ({ ...info })),
  ];
}

export function calendar(context: ApiContext): Calendar {
  let next = 0;
  return {
    calendars,
    async events(start, end) {
      const [shown, events] = await Promise.all([calendars(), load<StoredEvent>('Events', [start, end])]);
      const colors = new Map(shown.map(calendar => [calendar.id, calendar.color]));
      const found = events.filter(event => colors.has(event.calendarId)).map(({ repeat, reminder, access, version, ...event }): CalendarEvent => ({
        ...event, color: colors.get(event.calendarId)!,
      }));
      for (const source of shared.values()) {
        for (const event of source.events) if (event.start < end && event.end > start) found.push({ ...event });
      }
      return found.sort((a, b) => a.start - b.start || a.end - b.end);
    },
    onChanged(callback) {
      const notify = context.scope.guard(callback);
      listeners.add(notify);
      const stop = subscribe('session', { sender: name, path, interface: name, member: 'Changed' }, notify);
      return context.scope.disposable(() => { stop(); listeners.delete(notify); });
    },
    provide(own) {
      const calendarId = context.manifest.id + '/' + next++;
      function entries() {
        const { title, color } = own;
        const info = { id: calendarId, title, color, writable: false };
        const events = own.events.map(event => ({
          ...event, id: calendarId + '/' + event.id, calendarId, allDay: !!event.allDay, color,
        }));
        return { info, events };
      }
      let source = entries();
      shared.set(calendarId, source);
      const control = register(context, 'calendar', () => ({ info: source.info, events: source.events }), context.openSettings);
      const handle = context.scope.disposable(() => {
        control.dispose();
        shared.delete(calendarId);
        changed(context);
      });
      changed(context);
      return { ...handle, update(changes) {
        if (!shared.has(calendarId)) return;
        own = { ...own, ...changes };
        source = entries();
        shared.set(calendarId, source);
        changed(context);
      } };
    },
  };
}

export function search(context: ApiContext): Search {
  return { addProvider(provider) {
    let query = '';
    let revision = 0;
    let results: readonly SearchResult[] = [];
    const handle = register(context, 'search', () => ({
      query, title: provider.title,
      results: results.map(({ title, description, icon }) => ({
        title, description, icon: icon && resolveIcon(context, icon),
      })),
    }), async (action, value) => {
      if (action === 'search') {
        const request = ++revision;
        query = String(value);
        results = [];
        if (!query) return;
        const found = await provider.search(query);
        if (request === revision) { results = found.slice(0, 5); refresh(context); }
      } else if (action === 'activate') results[Number(value)]?.activate();
    });
    return handle;
  } };
}
