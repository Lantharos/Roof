import './platform/globals.ts';
import { typed } from './platform/dbus.ts';
import { command, serve } from './platform/native.ts';
import { discover, type Installed } from './runtime/installed/folders.ts';

function describe({ id, path, origin, manifest, problem, ignored }: Installed) {
  return {
    id: typed('s', id),
    path: typed('s', path),
    origin: typed('s', origin),
    name: typed('s', manifest?.name ?? id),
    version: typed('s', manifest?.version ?? ''),
    state: typed('s', manifest ? 'off' : 'invalid'),
    problem: typed('s', problem ?? ''),
    ignored: typed('as', ignored),
    enabled: typed('b', false),
  };
}

serve((id, { method }) => {
  if (method !== 'list') {
    command('answer', id, { error: 'Extension discovery is read-only' });
    return;
  }
  try {
    command('answer', id, { value: discover(false).map(describe) });
  } catch (error) {
    command('answer', id, { error: (error as Error).message });
  }
});
