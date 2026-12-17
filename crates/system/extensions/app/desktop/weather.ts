import type { Season, Weather, WeatherCondition, WeatherDay, WeatherHour, WeatherReport } from '@luft/extension-api';
import type { ApiContext } from '../api/v1/core/context.ts';
import { call, property, subscribe, typed } from '../platform/dbus.ts';
import { readKeys } from '../platform/dconf.ts';
import { after, cancel } from '../platform/native.ts';
import { spawn } from '../platform/process.ts';
import { monotonicMs } from '../platform/system.ts';

const location = 'org.freedesktop.GeoClue2';
const preference = '/com/lantharos/kestrel/online-lookups';
const interval = 30 * 60 * 1000;
const LATEST_TIME_S = 4_102_444_800;
const MOST_HOURS = 12;
const MOST_DAYS = 7;
const NORTHERN_SEASONS: Season[] = ['winter', 'winter', 'spring', 'spring', 'spring', 'summer', 'summer', 'summer', 'autumn', 'autumn', 'autumn', 'winter'];
const OPPOSITE: Record<Season, Season> = { winter: 'summer', spring: 'autumn', summer: 'winter', autumn: 'spring' };

function seasonAt(latitude: number, date: Date): Season {
  const northern = NORTHERN_SEASONS[date.getMonth()];
  return latitude >= 0 ? northern : OPPOSITE[northern];
}

function condition(code: number): WeatherCondition {
  if (code >= 95) return 'storm';
  if ((code >= 71 && code <= 77) || code === 85 || code === 86) return 'snow';
  if ((code >= 61 && code <= 67) || (code >= 80 && code <= 82)) return 'rain';
  if (code >= 51 && code <= 57) return 'drizzle';
  if (code === 45 || code === 48) return 'fog';
  return code >= 2 ? 'clouds' : 'clear';
}

const within = (value: unknown, lowest: number, highest: number): value is number => typeof value === 'number' && value >= lowest && value <= highest;
const isTime = (value: unknown): value is number => Number.isInteger(value) && within(value, 0, LATEST_TIME_S);
const tenth = (degrees: number) => (Math.round(degrees * 10) / 10).toFixed(1);
const isCode = (code: unknown): code is number => Number.isInteger(code) && within(code, 0, 99);
const isTemperature = (degrees: unknown): degrees is number => within(degrees, -100, 70);

function hourOf(value: unknown): WeatherHour {
  const { time, code, temperature, day } = value as Record<string, unknown>;
  if (!isTime(time) || !isCode(code) || !isTemperature(temperature) || typeof day !== 'boolean') throw new Error('The weather report is out of bounds');
  return { time: time * 1000, condition: condition(code), temperature, daytime: day };
}

function dayOf(value: unknown): WeatherDay {
  const { time, code, high, low } = value as Record<string, unknown>;
  if (!isTime(time) || !isCode(code) || !isTemperature(high) || !isTemperature(low)) throw new Error('The weather report is out of bounds');
  return { time: time * 1000, condition: condition(code), high, low };
}

function report(text: string, latitude: number): WeatherReport {
  const { time, code, temperature, precipitation, wind, day, sunrise, sunset, nextSunrise, hours, days } = JSON.parse(text) as Record<string, unknown>;
  if (!isTime(time) || !isTime(sunrise) || !isTime(sunset) || !isTime(nextSunrise) || !isCode(code) || !isTemperature(temperature) ||
    !within(precipitation, 0, 1000) || !within(wind, 0, 500) || typeof day !== 'boolean' || !Array.isArray(hours))
    throw new Error('The weather report is out of bounds');
  return {
    condition: condition(code),
    temperature,
    precipitation,
    wind,
    daytime: day,
    sunrise: sunrise * 1000,
    sunset: sunset * 1000,
    nextSunrise: nextSunrise * 1000,
    season: seasonAt(latitude, new Date(time * 1000)),
    time: time * 1000,
    hours: hours.slice(0, MOST_HOURS).map(hourOf),
    days: Array.isArray(days) ? days.slice(0, MOST_DAYS).map(dayOf) : [],
  };
}

async function nearby() {
  const [path] = await call<[string]>('system', location, '/org/freedesktop/GeoClue2/Manager', location + '.Manager', 'GetClient');
  const client = location + '.Client';
  const set = (key: string, type: string, value: unknown) =>
    call('system', location, path, 'org.freedesktop.DBus.Properties', 'Set', 'ssv', [client, key, typed(type, value)]);
  await set('DesktopId', 's', 'kestrel');
  await set('RequestedAccuracyLevel', 'u', 4);
  const found = Promise.withResolvers<string | null>();
  const timer = after(30000, () => found.resolve(null));
  const unwatch = subscribe('system', { sender: location, path, interface: client, member: 'LocationUpdated' },
    ({ args }) => found.resolve(String(args[1])));
  try {
    await call('system', location, path, client, 'Start');
    const point = await found.promise;
    if (!point) return null;
    const read = (name: string) => property<number>('system', location, point, location + '.Location', name);
    return await Promise.all([read('Latitude'), read('Longitude')] as const);
  } finally {
    cancel(timer);
    unwatch();
    await call('system', location, path, client, 'Stop');
  }
}

async function fetchWeather() {
  if (readKeys([preference])[preference] === false) return null;
  const place = await nearby();
  if (!place) return null;
  const [lat, lon] = place;
  const url = 'https://luft.computer/api/weather?lat=' + tenth(lat) + '&lon=' + tenth(lon);
  const text = await new Promise<string | null>(resolve => {
    let answer = '';
    spawn({ argv: ['/usr/bin/curl', '-q', '--silent', '--fail', '--max-time', '20', '--max-filesize', '8192', url],
      onLine(line) { answer += line; }, onExit(code) { resolve(code === 0 ? answer : null); } });
  });
  return text && text.length <= 8192 ? report(text, lat) : null;
}

const listeners = new Set<(value: WeatherReport) => void>();
let timer = 0;
let cached: WeatherReport | null = null;
let at = 0;
let pending: Promise<WeatherReport | null> | null = null;
async function current() {
  if (cached && monotonicMs() - at < interval) return cached;
  return pending ??= fetchWeather().catch(() => null).then(value => {
    pending = null;
    if (value) {
      at = monotonicMs();
      cached = value;
      for (const notify of listeners) notify(value);
    }
    return value;
  });
}
function schedule() {
  timer = after(interval, () => { void current(); schedule(); });
}
export function weather({ scope }: ApiContext): Weather {
  return { current, onChanged(changed) {
    const notify = scope.guard(changed);
    if (!listeners.size) schedule();
    listeners.add(notify);
    return scope.disposable(() => {
      listeners.delete(notify);
      if (!listeners.size) cancel(timer);
    });
  } };
}
