import { readText, watchFile } from '../platform/files.ts';
import { developmentPath } from '../platform/system.ts';

const PUBLISHED = '/run/luft/policy/policy.json';

interface Published {
  extensions?: { unreviewed?: boolean };
}

export class Policy {
  private readonly file = developmentPath('ROOF_POLICY') ?? PUBLISHED;
  private readonly listeners = new Set<() => void>();
  private published = this.read();
  private readonly unwatch = watchFile(this.file, () => {
    const published = this.read();
    if (JSON.stringify(published) === JSON.stringify(this.published)) return;
    this.published = published;
    for (const listener of [...this.listeners]) listener();
  });

  get unreviewedExtensions(): boolean {
    return this.published.extensions?.unreviewed ?? true;
  }

  watch(changed: () => void): () => void {
    this.listeners.add(changed);
    return () => this.listeners.delete(changed);
  }

  destroy(): void {
    this.unwatch();
    this.listeners.clear();
  }

  private read(): Published {
    try {
      return JSON.parse(readText(this.file) ?? '{}') as Published;
    } catch (error) {
      console.warn(`Couldn't read the policy: ${(error as Error).message}`);
      return {};
    }
  }
}
