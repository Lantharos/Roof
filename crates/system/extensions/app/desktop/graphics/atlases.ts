import { command, request } from '../../platform/native.ts';

interface Packed {
  file: string;
  pictures: number[];
  count: number;
  grid: [number, number];
}

export interface Atlas extends Packed { id: number }

export interface AtlasHost {
  load(file: string): number;
  forget(sheet: number): void;
  changed(): void;
  failed(error: Error): void;
}

const MOST_PICTURES = 8;
let packs = 0;

/** The picture atlases of a layer, which keep what they show until the next pictures are packed. */
export class Atlases {
  private readonly shown = new Map<string, Atlas & { pack: number }>();
  private readonly wanted = new Map<string, number>();

  constructor(private readonly names: readonly string[], private readonly host: AtlasHost) {}

  sheets(): (number | undefined)[] {
    return this.names.map(name => this.shown.get(name)?.id);
  }

  each(use: (name: string, atlas: Atlas) => void): void {
    for (const [name, atlas] of this.shown) use(name, atlas);
  }

  show(name: string, paths: readonly string[]): number {
    if (!this.names.includes(name)) throw new Error('Unknown atlas ' + name);
    const pack = ++packs;
    this.wanted.set(name, pack);
    if (!paths.length) {
      this.replace(name);
      return 0;
    }
    const taken = paths.slice(0, MOST_PICTURES);
    const current = () => this.wanted.get(name) === pack;
    void request<Packed>('atlas', [pack, taken]).then(packed => {
      if (current()) this.replace(name, packed, pack);
      else command('dropAtlas', pack);
    }, (error: Error) => {
      if (!current()) return;
      this.replace(name);
      this.host.failed(error);
    });
    return taken.length;
  }

  dispose(): void {
    this.wanted.clear();
    for (const name of [...this.shown.keys()]) this.drop(name);
  }

  private replace(name: string, packed?: Packed, pack = 0): void {
    this.drop(name);
    if (packed) this.shown.set(name, { ...packed, pack, id: this.host.load(packed.file) });
    this.host.changed();
  }

  private drop(name: string): void {
    const atlas = this.shown.get(name);
    if (!atlas) return;
    this.shown.delete(name);
    this.host.forget(atlas.id);
    command('dropAtlas', atlas.pack);
  }
}
