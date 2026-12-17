import type { Calendar, CalendarEvent, CalendarInfo, Search, SearchResult } from '@luft/extension-api';
import type { ApiContext } from '../api/v1/core/context.ts';
import { confinedPath, reachableFolders } from '../api/v1/core/confined.ts';
import { call, subscribe } from '../platform/dbus.ts';
import { register, refresh } from './state.ts';

const name = 'com.lantharos.Calendar1';
const path = '/com/lantharos/Calendar1';

async function load<T>(method: string, args: number[] = []): Promise<T[]> {
  const [json] = await call<[string]>('session', name, path, name, method, args.length ? 'xx' : '', args);
  return JSON.parse(json) as T[];
}

export function calendar(context: ApiContext): Calendar {
  let next = 0;
  return {
    async calendars() { return (await load<CalendarInfo & { shown: boolean }>('Calendars')).filter(calendar => calendar.shown); },
    async events(start, end) {
      const [calendars, events] = await Promise.all([this.calendars(), load<CalendarEvent>('Events', [start, end])]);
      const colors = new Map(calendars.map(calendar => [calendar.id, calendar.color]));
      return events.filter(event => colors.has(event.calendarId)).map(event => ({ ...event, color: colors.get(event.calendarId)! }));
    },
    onChanged: callback => context.scope.disposable(subscribe('session', { sender: name, path, interface: name, member: 'Changed' }, context.scope.guard(callback))),
    provide(own) {
      const calendarId = context.manifest.id + '/' + next++;
      const control = register(context, 'calendar', () => ({
        events: own.events.map(event => ({ ...event, id: calendarId + '/' + event.id, allDay: !!event.allDay, color: own.color })),
      }), context.openSettings);
      return { ...control, update(changes) { own = { ...own, ...changes }; refresh(); } };
    },
  };
}

export function search(context: ApiContext): Search {
  return { addProvider(provider) {
    let query = '';
    let results: readonly SearchResult[] = [];
    const handle = register(context, 'search', () => ({
      query,
      results: results.map(({ title, description, icon }) => ({
        title, description, icon: icon && confinedPath(reachableFolders(context), icon),
      })),
    }), async (action, value) => {
      if (action === 'search') {
        const text = query = String(value);
        results = [];
        if (!text) return;
        const found = await provider.search(text);
        if (text === query) { results = found; refresh(); }
      } else if (action === 'activate') results[Number(value)]?.activate();
    });
    return handle;
  } };
}
