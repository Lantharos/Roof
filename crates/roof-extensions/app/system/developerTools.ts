import { call, subscribe } from '../platform/dbus.ts';

const GREETER = 'com.lantharos.Greeter1';
const GREETER_PATH = '/com/lantharos/Greeter1';
const PROPERTIES = 'org.freedesktop.DBus.Properties';
const SWITCH = 'DeveloperTools';

export class DeveloperTools {
  private on: boolean | null = null;
  private readonly listeners = new Set<() => void>();
  private readonly unsubscribe = subscribe('system', { sender: GREETER, path: GREETER_PATH, interface: PROPERTIES, member: 'PropertiesChanged' }, ({ args }) => {
    const [name, changed, invalidated] = args as [string, Record<string, unknown>, string[]];
    if (name !== GREETER) return;
    if (SWITCH in changed) this.answer(changed[SWITCH] === true);
    else if (invalidated.includes(SWITCH)) void this.read();
  });

  constructor() {
    void this.read();
  }

  get known(): boolean | null {
    return this.on;
  }

  refresh(): void {
    void this.read();
  }

  watch(changed: () => void): () => void {
    this.listeners.add(changed);
    return () => this.listeners.delete(changed);
  }

  destroy(): void {
    this.unsubscribe();
    this.listeners.clear();
  }

  private answer(on: boolean): void {
    if (on === this.on) return;
    this.on = on;
    for (const listener of [...this.listeners]) listener();
  }

  private async read(): Promise<void> {
    try {
      const [on] = await call<[boolean]>('system', GREETER, GREETER_PATH, PROPERTIES, 'Get', 'ss', [GREETER, SWITCH]);
      this.answer(on === true);
    } catch (error) {
      this.answer(false);
      console.warn(`Couldn't tell whether developer tools are on: ${(error as Error).message}`);
    }
  }
}
