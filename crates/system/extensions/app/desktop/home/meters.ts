import { property, subscribe } from '../../platform/dbus.ts';
import { makeFolder, readText, writeText } from '../../platform/files.ts';
import { request } from '../../platform/native.ts';
import { monotonicMs, stateDir } from '../../platform/system.ts';

const manager = 'org.freedesktop.NetworkManager';
const root = '/org/freedesktop/NetworkManager';
async function connection() {
  const get = <T>(path: string, iface: string, key: string) =>
    property<T>('system', manager, path, manager + iface, key);
  const path = await get<string>(root, '', 'PrimaryConnection');
  if (path === '/') return;
  const active = <T>(key: string) => get<T>(path, '.Connection.Active', key);
  const [[first], config, name] = await Promise.all([active<string[]>('Devices'), active<string>('Ip4Config'), active<string>('Id')]);
  if (!first) return;
  const [device, kind, addresses] = await Promise.all([
    get<string>(first, '.Device', 'Interface'), get<number>(first, '.Device', 'DeviceType'),
    config !== '/' ? get<{ address: string }[]>(config, '.IP4Config', 'AddressData') : [],
  ]);
  const speed = kind === 1 ? await get<number>(first, '.Device.Wired', 'Speed')
    : kind === 2 ? await get<number>(first, '.Device.Wireless', 'Bitrate') / 1000 : 0;
  return { name, device, wireless: kind === 2, speed, address: addresses[0]?.address };
}

let link: ReturnType<typeof connection> | undefined;
let watching = 0;
let unsubscribe: () => void;
export function followNetwork(active: boolean) {
  watching += active ? 1 : -1;
  if (active && watching === 1) {
    link = undefined;
    unsubscribe = subscribe('system', { sender: manager, interface: 'org.freedesktop.DBus.Properties', member: 'PropertiesChanged' }, event => {
      const fields = event.args[1] as Record<string, unknown>;
      const invalidated = event.args[2] as string[];
      if (['PrimaryConnection', 'Devices', 'Interface', 'Ip4Config', 'AddressData', 'Speed', 'Bitrate', 'Id']
        .some(key => key in fields || invalidated.includes(key))) link = undefined;
    });
  } else if (!active && !watching) unsubscribe();
}

interface Counters { device: string; down: number; up: number }
interface Start { day: number; boot: number; devices: Record<string, { down: number; up: number }> }
let start: Start | undefined;
let boot: number | undefined;
const folder = `${stateDir}/roof`;
const file = `${folder}/usage.json`;

function today({ device, down, up }: Counters) {
  if (!device) return 0;
  const day = new Date().setHours(0, 0, 0, 0);
  boot ??= Number(/^btime (\d+)$/m.exec(readText('/proc/stat') ?? '')?.[1] ?? 0) * 1000;
  if (!start) {
    const stored = readText(file);
    if (stored) {
      try { start = JSON.parse(stored); } catch { start = undefined; }
    }
  }
  if (start?.day !== day || start.boot !== boot) start = { day, boot, devices: {} };
  const previous = start.devices[device];
  if (!previous || previous.down > down || previous.up > up) {
    start.devices[device] = boot >= day ? { down: 0, up: 0 } : { down, up };
    makeFolder(folder);
    void writeText(file, JSON.stringify(start));
  }
  return down + up - start.devices[device].down - start.devices[device].up;
}

export async function traffic() {
  link ??= connection().catch(() => undefined);
  const info = await link;
  const totals = await request<Counters>('desktopSample', 'network:' + (info?.device ?? ''));
  return { ...info, ...totals, today: today(totals), at: monotonicMs() };
}

let measured: { at: number; values: Promise<unknown> } | undefined;
export function usage() {
  const at = monotonicMs();
  if (!measured || at - measured.at > 3_600_000) measured = { at, values: request('desktopSample', 'usage') };
  return measured.values;
}
