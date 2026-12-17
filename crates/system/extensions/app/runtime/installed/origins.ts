import { join, parent, systemOnly } from '../../platform/files.ts';
import { dataDir, developmentPath, uid } from '../../platform/system.ts';

export type Origin = 'store' | 'store-sandboxed' | 'copy' | 'development' | 'folder' | 'own';

export interface Source {
  origin: Origin;
  folder: string;
  heldBySystem: boolean;
}

const STORE = '/var/lib/luft/extensions';
const SANDBOXED_STORE = '/var/lib/luft/sandboxed-extensions';
const UNREVIEWED = '/var/lib/luft/unreviewed-extensions';

export const onlySystemCanChange = (path: string) => systemOnly(path);

export const onlySystemCanChangeFile = (path: string) => systemOnly(path, true) && systemOnly(parent(path));

export function unreviewedSource(): Source {
  const unreviewed = developmentPath('ROOF_UNREVIEWED_EXTENSIONS');
  return { origin: 'copy', folder: unreviewed ?? join(UNREVIEWED, `${uid}`), heldBySystem: !unreviewed };
}

export function sources(): Source[] {
  const store = developmentPath('ROOF_STORE_EXTENSIONS');
  const sandboxedStore = developmentPath('ROOF_SANDBOXED_STORE_EXTENSIONS');
  const development = developmentPath('ROOF_DEVELOPMENT_EXTENSIONS');
  return [
    { origin: 'store', folder: store ?? join(STORE, `${uid}`), heldBySystem: !store },
    { origin: 'store-sandboxed', folder: sandboxedStore ?? join(SANDBOXED_STORE, `${uid}`), heldBySystem: !sandboxedStore },
    unreviewedSource(),
    ...development ? [{ origin: 'development' as const, folder: development, heldBySystem: false }] : [],
    { origin: 'own', folder: join(dataDir, 'luft', 'extensions'), heldBySystem: false },
  ];
}

export const unreviewed = (origin: Origin) => origin === 'copy' || origin === 'folder';

export const vouchedFor = (origin: Origin) => origin === 'store' || origin === 'development';

export const reviewed = (origin: Origin) => vouchedFor(origin) || origin === 'store-sandboxed';
