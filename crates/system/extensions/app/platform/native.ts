interface Natives {
  log(text: string): void;
  sync(op: string, json: string): string;
  send(op: string, id: number, json: string): void;
  timer(id: number, milliseconds: number): void;
  cancelTimer(id: number): void;
  load(source: string, name: string): [Promise<unknown>, Record<string, unknown>];
  zoneChanged(): void;
  owner(): string | undefined;
  setOwner(owner: string | undefined): void;
  register(
    receive: (kind: string, id: number, json: string) => void,
    fire: (ids: number[]) => void,
  ): void;
}

declare global {
  var roof: Natives | undefined;
}

const bridge = globalThis.roof!;
delete globalThis.roof;

type Waiting = { resolve(value: unknown): void; reject(error: Error): void };

let next = 1;
const waiting = new Map<number, Waiting>();
const streams = new Map<number, (event: unknown) => void>();
const timers = new Map<number, () => void>();

export const natives = bridge;

export function sync<Answer>(op: string, args: unknown = null): Answer {
  return JSON.parse(bridge.sync(op, JSON.stringify(args))) as Answer;
}

export function request<Answer>(op: string, args: unknown = null): Promise<Answer> {
  const id = next++;
  return new Promise<Answer>((resolve, reject) => {
    waiting.set(id, { resolve: resolve as (value: unknown) => void, reject });
    bridge.send(op, id, JSON.stringify(args));
  });
}

export function stream(op: string, args: unknown, received: (event: unknown) => void): number {
  const id = next++;
  streams.set(id, received);
  bridge.send(op, id, JSON.stringify(args));
  return id;
}

export function command(op: string, id: number, args: unknown = null): void {
  bridge.send(op, id, JSON.stringify(args));
}

export function endStream(id: number): void {
  streams.delete(id);
}

export function after(milliseconds: number, fired: () => void): number {
  const id = next++;
  timers.set(id, fired);
  bridge.timer(id, milliseconds);
  return id;
}

export function cancel(id: number): void {
  if (timers.delete(id)) bridge.cancelTimer(id);
}

/** Runs a callback as an extension's code, along with everything it awaits. */
export function runAs<Result>(owner: string | undefined, callback: () => Result): Result {
  const previous = bridge.owner();
  bridge.setOwner(owner);
  try {
    return callback();
  } finally {
    bridge.setOwner(previous);
  }
}

let stopped: (owner: string | null) => void = () => {};

export function whenStopped(told: typeof stopped): void {
  stopped = told;
}

let service: (id: number, call: { method: string; args: unknown[] }) => void = () => {};

export function serve(answer: typeof service): void {
  service = answer;
}

bridge.register(
  (kind, id, json) => {
    const value = JSON.parse(json) as unknown;
    if (kind === 'event') return streams.get(id)?.(value);
    if (kind === 'service') return service(id, value as { method: string; args: unknown[] });
    if (kind === 'stopped') return stopped(value as string | null);
    const pending = waiting.get(id);
    if (pending) {
      waiting.delete(id);
      if (kind === 'reply') pending.resolve(value);
      else pending.reject(new Error(value as string));
      return;
    }
    if (kind === 'failed') streams.get(id)?.({ error: value });
  },
  ids => {
    for (const id of ids) {
      const fired = timers.get(id);
      timers.delete(id);
      fired?.();
    }
  },
);
