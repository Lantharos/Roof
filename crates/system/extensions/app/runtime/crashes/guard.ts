import { join, makeFolder, parent, readText, writeNow } from '../../platform/files.ts';
import { getenv, monotonicMs, stateDir } from '../../platform/system.ts';
import { afterCrash, type Record } from './count.ts';

const CRASHES_BEFORE_OFF = 2;
const restartedAfterCrash = getenv('ROOF_EXTENSIONS_RESTARTED') !== null;

const culprits = ({ crashes }: Record) => Object.keys(crashes).filter(id => crashes[id]! >= CRASHES_BEFORE_OFF);

export class CrashGuard {
  private readonly file = join(stateDir, 'roof', 'extensions-running.json');
  private readonly record: Record;
  private desktop: Record = { started: -Infinity, running: [], crashes: {}, turnedOff: [] };
  readonly culprits: string[];
  private written = '';

  constructor() {
    const now = monotonicMs() * 1000;
    this.record = restartedAfterCrash ? this.afterCrash(now) : { started: now, running: [], crashes: {}, turnedOff: [] };
    this.culprits = culprits(this.record);
    for (const id of this.culprits) delete this.record.crashes[id];
    this.record.turnedOff = [...new Set([...this.record.turnedOff, ...this.culprits])];
  }

  get turnedOffLately(): readonly string[] {
    return this.record.turnedOff;
  }

  private afterCrash(now: number): Record {
    try {
      return afterCrash(JSON.parse(readText(this.file) ?? '') as Record, now);
    } catch {
      return { started: now, running: [], crashes: {}, turnedOff: [] };
    }
  }

  desktopCrashed(drawing: string[]): string[] {
    this.desktop = afterCrash({ ...this.desktop, running: drawing }, monotonicMs() * 1000);
    return culprits(this.desktop);
  }

  running(ids: string[]): void {
    this.record.running = [...ids].sort();
    const record = JSON.stringify(this.record);
    if (record === this.written) return;
    makeFolder(parent(this.file));
    writeNow(this.file, record);
    this.written = record;
  }
}
