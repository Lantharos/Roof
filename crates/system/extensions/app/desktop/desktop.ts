import type { Basics, Capabilities, Capability, Manifest } from '@luft/extension-api';

import type { ApiContext } from '../api/v1/core/context.ts';

type PanelServices = Pick<Basics, 'desktop' | 'power' | 'appearance' | 'widgets' | 'pickFiles' | 'chooseFiles' | 'saveFile'>;

export interface Desktop {
  readonly active: boolean;
  watch(changed: () => void): () => void;
  services(context: ApiContext): PanelServices;
  capability<K extends Exclude<Capability, 'helper'>>(name: K, context: ApiContext): Capabilities[K];
  sandbox: {
    start(context: ApiContext, failed: (error: unknown) => void): Promise<void>;
    turnedOff(path: string, manifest: Manifest): void;
  };
}
