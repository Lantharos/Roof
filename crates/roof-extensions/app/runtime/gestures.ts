import { monotonicMs } from '../platform/system.ts';

const TRUSTED_FOR_MS = 10_000;

export class Gestures {
  private last = 0;

  used(): void {
    this.last = monotonicMs();
  }

  get recent(): boolean {
    return !!this.last && monotonicMs() - this.last < TRUSTED_FOR_MS;
  }
}
