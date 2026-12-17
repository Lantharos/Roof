import { command, endStream, request, stream } from './native.ts';

export type Bus = 'session' | 'system';

export interface CallOptions {
  timeout?: number;
  interactive?: boolean;
  noAutoStart?: boolean;
}

export interface Signal {
  sender: string | null;
  path: string;
  interface: string;
  member: string;
  args: unknown[];
}

export interface Typed {
  $type: string;
  value: unknown;
}

export const typed = (type: string, value: unknown): Typed => ({ $type: type, value });

export function call<Reply extends unknown[] = unknown[]>(
  bus: Bus, destination: string, path: string, iface: string, method: string, signature = '', args: unknown[] = [], options: CallOptions = {},
): Promise<Reply> {
  return request<Reply>('call', {
    bus, destination, path, interface: iface, method, signature, args,
    timeout: options.timeout === undefined ? undefined : options.timeout / 1000, interactive: !!options.interactive, noAutoStart: !!options.noAutoStart,
  });
}

export async function property<Value>(bus: Bus, destination: string, path: string, iface: string, name: string): Promise<Value> {
  const [value] = await call<[Value]>(bus, destination, path, 'org.freedesktop.DBus.Properties', 'Get', 'ss', [iface, name]);
  return value;
}

export function subscribe(
  bus: Bus, match: { sender?: string; path?: string; interface?: string; member?: string }, received: (signal: Signal) => void,
): () => void {
  const id = stream('watch', { bus, ...match }, event => {
    if (typeof event === 'object' && event !== null && 'error' in event) console.warn(`Could not watch ${match.member}: ${event.error}`);
    else received(event as Signal);
  });
  return () => {
    endStream(id);
    command('unwatch', id);
  };
}
