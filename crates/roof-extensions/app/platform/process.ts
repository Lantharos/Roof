import { command, endStream, stream } from './native.ts';

export interface Running {
  readonly id: number;
  write(line: string): void;
  closeInput(): void;
  stop(): void;
}

export interface SpawnOptions {
  argv: string[];
  cwd?: string;
  env?: Record<string, string>;
  onLine?(line: string): void;
  onExit?(code: number | null): void;
}

export function spawn({ argv, cwd, env, onLine, onExit }: SpawnOptions): Running {
  const id = stream('spawn', { argv, cwd, env }, event => {
    const happened = event as { line?: string; exit?: number | null; error?: string };
    if (happened.line !== undefined) return onLine?.(happened.line);
    endStream(id);
    command('exited', id);
    if (happened.error) console.warn(`${argv[0]} couldn't start: ${happened.error}`);
    onExit?.(happened.exit ?? null);
  });
  return {
    id,
    write: line => command('input', id, line),
    closeInput: () => command('closeInput', id),
    stop: () => command('stop', id),
  };
}

export const run = (argv: string[]) => new Promise<number | null>(resolve => spawn({ argv, onExit: resolve }));

