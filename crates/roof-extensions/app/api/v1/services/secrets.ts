import type { Secrets } from '@luft/extension-api';

import { call, subscribe, typed } from '../../../platform/dbus.ts';
import type { ApiContext } from '../core/context.ts';

const SECRETS = 'org.freedesktop.secrets';
const SERVICE_PATH = '/org/freedesktop/secrets';
const SERVICE = 'org.freedesktop.Secret.Service';
const DEFAULT_COLLECTION = '/org/freedesktop/secrets/aliases/default';
const SCHEMA = 'com.lantharos.Kestrel.ExtensionSecret';
const NO_PROMPT = '/';

type Secret = [session: string, parameters: number[], value: number[], contentType: string];

let session: Promise<string> | null = null;

const openSession = () => session ??= call<[unknown, string]>('session', SECRETS, SERVICE_PATH, SERVICE, 'OpenSession', 'sv',
  ['plain', typed('s', '')]).then(([, path]) => path, error => {
  session = null;
  throw error;
});

function prompted(prompt: string): Promise<void> {
  if (prompt === NO_PROMPT) return Promise.resolve();
  return new Promise((resolve, reject) => {
    const stop = subscribe('session', { path: prompt, interface: 'org.freedesktop.Secret.Prompt', member: 'Completed' }, ({ args: [dismissed] }) => {
      stop();
      if (dismissed) reject(new Error('The keyring stayed locked'));
      else resolve();
    });
    call('session', SECRETS, prompt, 'org.freedesktop.Secret.Prompt', 'Prompt', 's', ['']).catch(error => {
      stop();
      reject(error);
    });
  });
}

async function unlock(paths: string[]): Promise<void> {
  if (!paths.length) return;
  const [, prompt] = await call<[string[], string]>('session', SECRETS, SERVICE_PATH, SERVICE, 'Unlock', 'ao', [paths]);
  await prompted(prompt);
}

async function search(attributes: Record<string, string>): Promise<string[]> {
  const [unlocked, locked] = await call<[string[], string[]]>('session', SECRETS, SERVICE_PATH, SERVICE, 'SearchItems', 'a{ss}',
    [{ 'xdg:schema': SCHEMA, ...attributes }]);
  await unlock(locked);
  return [...unlocked, ...locked];
}

const decode = (bytes: number[]) => new TextDecoder().decode(new Uint8Array(bytes));

export async function forgetSecrets(id: string): Promise<void> {
  try {
    for (const item of await search({ extension: id })) await call('session', SECRETS, item, 'org.freedesktop.Secret.Item', 'Delete');
  } catch (error) {
    console.warn(`The secrets of ${id} couldn't be deleted: ${(error as Error).message}`);
  }
}

export function secretsApi({ manifest, name }: ApiContext): Secrets {
  const attributes = (key: string) => ({ extension: manifest.id, key });
  return {
    get: async key => {
      try {
        const [item] = await search(attributes(key));
        if (!item) return null;
        const [found] = await call<[Record<string, Secret>]>('session', SECRETS, SERVICE_PATH, SERVICE, 'GetSecrets', 'aoo', [[item], await openSession()]);
        const secret = found[item];
        return secret ? decode(secret[2]) : null;
      } catch {
        return null;
      }
    },
    set: async (key, secret) => {
      await unlock([DEFAULT_COLLECTION]);
      const properties = {
        'org.freedesktop.Secret.Item.Label': typed('s', `${name}: ${key}`),
        'org.freedesktop.Secret.Item.Attributes': typed('a{ss}', { 'xdg:schema': SCHEMA, ...attributes(key) }),
      };
      const value: Secret = [await openSession(), [], [...new TextEncoder().encode(secret)], 'text/plain'];
      const [, prompt] = await call<[string, string]>('session', SECRETS, DEFAULT_COLLECTION, 'org.freedesktop.Secret.Collection', 'CreateItem',
        'a{sv}(oayays)b', [properties, value, true]);
      await prompted(prompt);
    },
    delete: async key => {
      for (const item of await search(attributes(key))) await call('session', SECRETS, item, 'org.freedesktop.Secret.Item', 'Delete');
    },
  };
}
