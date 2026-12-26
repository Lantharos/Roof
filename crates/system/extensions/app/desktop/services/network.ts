import type { Network, RequestOptions, Response } from '@luft/extension-api';

import type { ApiContext } from '../../api/v1/core/context.ts';
import { command, endStream, stream } from '../../platform/native.ts';

type Reply = Omit<Response, 'json'>;

async function fetchText(url: string, hosts: string[], options: RequestOptions, owner?: ApiContext): Promise<Response> {
  const request = Promise.withResolvers<Reply>();
  const { headers, method, body, timeout } = options;
  const id = stream('fetch', { url, hosts, headers, method, body, timeout, weather: !owner }, value => {
    const reply = value as Reply | { error: string };
    if ('error' in reply) request.reject(new Error(reply.error));
    else request.resolve(reply);
  });
  const stop = () => {
    endStream(id);
    command('endFetch', id);
  };
  const handle = owner?.scope.disposable(() => {
    stop();
    if (!owner.scope.open) request.reject(new Error('The extension stopped'));
  });
  try {
    const response = await request.promise;
    return { ...response, json: <Value>() => JSON.parse(response.text) as Value };
  } finally {
    if (handle) handle.dispose();
    else stop();
  }
}

export function network(context: ApiContext): Network {
  const hosts = context.manifest.network!.hosts;
  return { fetch: (url, options = {}) => fetchText(url, hosts, options, context) };
}

export const weatherRequest = (url: string) => fetchText(url, ['luft.computer'], {});
