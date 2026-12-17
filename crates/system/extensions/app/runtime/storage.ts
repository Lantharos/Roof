import type { Stored } from '@luft/extension-api';

import { cancel, after } from '../platform/native.ts';
import { makeFolder, parent, readText, removeTree, writeNow, writeText } from '../platform/files.ts';
import { storageFile } from './installed/folders.ts';

const LIMIT_BYTES = 1024 * 1024;
const WRITE_DELAY_MS = 1000;
const BRACES_LESS_LAST_COMMA = 1;

const entrySize = (key: string, encoded: string) => JSON.stringify(key).length + encoded.length + ':,'.length;

export class StoredValues {
  private readonly file: string;
  private values: Record<string, Stored>;
  private readonly sizes = new Map<string, number>();
  private size = BRACES_LESS_LAST_COMMA;
  private timer = 0;
  private writing = false;
  private changedWhileWriting = false;
  private forgottenWhileWriting = false;

  constructor(id: string) {
    this.file = storageFile(id);
    this.values = this.read();
    for (const [key, value] of Object.entries(this.values)) this.resize(key, entrySize(key, JSON.stringify(value)));
  }

  private read(): Record<string, Stored> {
    try {
      return JSON.parse(readText(this.file) ?? '{}') as Record<string, Stored>;
    } catch {
      return {};
    }
  }

  private resize(key: string, size: number): void {
    this.size += size - (this.sizes.get(key) ?? 0);
    if (size) this.sizes.set(key, size);
    else this.sizes.delete(key);
  }

  get(key: string): Stored | undefined {
    return this.values[key];
  }

  keys(): string[] {
    return Object.keys(this.values);
  }

  set(key: string, value: Stored): void {
    const encoded = JSON.stringify(value);
    const size = entrySize(key, encoded);
    if (this.size - (this.sizes.get(key) ?? 0) + size > LIMIT_BYTES) throw new Error('Storage holds at most 1 MB');
    this.resize(key, size);
    this.values[key] = JSON.parse(encoded) as Stored;
    this.queueWrite();
  }

  delete(key: string): void {
    if (!(key in this.values)) return;
    delete this.values[key];
    this.resize(key, 0);
    this.queueWrite();
  }

  private queueWrite(): void {
    this.timer ||= after(WRITE_DELAY_MS, () => {
      this.timer = 0;
      this.write();
    });
  }

  flush(): void {
    if (!this.timer && !this.changedWhileWriting) return;
    cancel(this.timer);
    this.timer = 0;
    this.changedWhileWriting = this.writing;
    makeFolder(parent(this.file));
    writeNow(this.file, JSON.stringify(this.values));
  }

  private write(): void {
    if (this.writing) {
      this.changedWhileWriting = true;
      return;
    }
    this.writing = true;
    makeFolder(parent(this.file));
    writeText(this.file, JSON.stringify(this.values))
      .catch(error => console.warn(`What an extension stored could not be written: ${(error as Error).message}`))
      .finally(() => this.written());
  }

  private written(): void {
    this.writing = false;
    if (this.forgottenWhileWriting) removeTree(this.file);
    this.forgottenWhileWriting = false;
    if (!this.changedWhileWriting) return;
    this.changedWhileWriting = false;
    this.write();
  }

  forget(): void {
    cancel(this.timer);
    this.timer = 0;
    this.changedWhileWriting = false;
    this.forgottenWhileWriting = this.writing;
    this.values = {};
    this.sizes.clear();
    this.size = BRACES_LESS_LAST_COMMA;
    removeTree(this.file);
  }
}
