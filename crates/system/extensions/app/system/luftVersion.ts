import { call } from '../platform/dbus.ts';
import { join, makeFolder, parent, readText, writeNow } from '../platform/files.ts';
import { stateDir } from '../platform/system.ts';

const NIGHTLY = '-nightly.';
const NUMBER = /^\d+$/;
const UPDATER = 'com.lantharos.Updater1';
const UPDATER_PATH = '/com/lantharos/Updater1';
const VERSION_LABEL = 'org.opencontainers.image.version';
const BOOT_ID = '/proc/sys/kernel/random/boot_id';
const DEPLOYMENT = /(?:^|\s)(?:composefs|ostree)=(\S+)/;
const CALL_TIMEOUT = 30000;

interface Booted {
  image?: { imageDigest?: string; version?: string | null };
}

interface UpdaterStatus {
  host: { status: { booted: Booted | null } };
  configs: Record<string, { config?: { Labels?: Record<string, string> } }>;
}

const remembered = join(stateDir, 'roof', 'luft-version');
const running = readText('/proc/cmdline')?.match(DEPLOYMENT)?.[1] ?? readText(BOOT_ID)?.trim() ?? '';

export function rememberedLuftVersion(): string | null {
  const [deployment, version] = (readText(remembered) ?? '').trim().split(' ');
  return deployment === running && version ? version : null;
}

function bootedVersion({ host, configs }: UpdaterStatus): string | null {
  const image = host.status.booted?.image;
  return configs[image?.imageDigest ?? '']?.config?.Labels?.[VERSION_LABEL] ?? image?.version ?? null;
}

export async function askLuftVersion(): Promise<string | null> {
  try {
    const [status] = await call<[string]>('system', UPDATER, UPDATER_PATH, UPDATER, 'Status', '', [], { timeout: CALL_TIMEOUT });
    const version = bootedVersion(JSON.parse(status) as UpdaterStatus);
    if (version) {
      makeFolder(parent(remembered));
      writeNow(remembered, `${running} ${version}`);
    }
    return version;
  } catch (error) {
    console.warn(`The version of Luft running couldn't be found: ${(error as Error).message}`);
    return null;
  }
}

type Parsed = [major: number, release: number, released: number, nightly: number];

export function parseLuftVersion(text: string): Parsed | null {
  const [release, nightly, extra] = text.split(NIGHTLY);
  if (extra !== undefined || (nightly !== undefined && !NUMBER.test(nightly))) return null;
  const [major, minor, ...rest] = release.split('.');
  if (rest.length || !NUMBER.test(major ?? '') || !NUMBER.test(minor ?? '')) return null;
  return [Number(major), Number(minor), nightly === undefined ? 1 : 0, Number(nightly ?? 0)];
}

export function luftVersionAtLeast(running: string, minimum: string): boolean {
  const have = parseLuftVersion(running);
  const needed = parseLuftVersion(minimum);
  if (!have || !needed) return false;
  const differs = have.findIndex((part, index) => part !== needed[index]);
  return differs === -1 || have[differs] > needed[differs];
}
