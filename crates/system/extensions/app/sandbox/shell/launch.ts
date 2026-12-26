import type { Manifest } from '@luft/extension-api';

import { awaitHelper } from '../../api/v1/core/helper.ts';
import { confinedPath } from '../../api/v1/core/confined.ts';
import type { ApiContext } from '../../api/v1/core/context.ts';
import { makeFolder } from '../../platform/files.ts';
import { sync } from '../../platform/native.ts';
import { spawn, type SpawnOptions } from '../../platform/process.ts';
import { dataFolder } from '../../runtime/installed/folders.ts';

let sequence = 0;

function launch(path: string, manifest: Manifest, args: string[], events: Omit<SpawnOptions, 'argv'>) {
  const data = dataFolder(manifest.id);
  makeFolder(data);
  return spawn({
    ...events,
    argv: [
      '/usr/bin/systemd-run', '--user', '--quiet', '--scope', '--collect', '--slice=app.slice',
      `--unit=roof-extension-${manifest.id.replaceAll('-', '_')}-${Date.now()}-${++sequence}.scope`,
      '-p', 'PartOf=kestrel.service', '-p', 'Before=kestrel.service',
      '-p', 'MemoryMax=768M', '-p', 'MemorySwapMax=0', '-p', 'TasksMax=64', '-p', 'CPUWeight=20',
      '--', sync<string>('executable'), '--isolate', path, data, ...args,
    ],
  });
}

export const spawnHost = ({ path, manifest }: ApiContext, onLine: (line: string, bytes: number) => void, onExit: (code: number | null) => void) =>
  launch(path, manifest, [], { onLine, onExit });

export async function runSandboxedTurnedOffHelper(path: string, manifest: Manifest): Promise<void> {
  const helper = manifest.helper;
  if (!helper?.turnedOff) return;
  const args = [confinedPath([path], helper.path), ...helper.turnedOff];
  await awaitHelper(ended => launch(path, manifest, args, { onExit: ended }));
}
