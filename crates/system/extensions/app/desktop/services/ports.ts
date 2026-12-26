import { call, subscribe } from '../../platform/dbus.ts';
import type { ExtensionManager } from '../../runtime/manager.ts';

const firewall = 'com.lantharos.Firewall1';
const dbus = 'org.freedesktop.DBus';

export function followPorts(manager: ExtensionManager) {
  let present = false;
  let sending = false;
  let sent: string | null = null;

  async function sync() {
    if (sending || !present) return;
    const ports = new Map<string, [number, string]>();
    for (const { id } of manager.all) {
      const instance = manager.instance(id);
      if (!instance?.running) continue;
      for (const { port, protocol } of instance.manifest.network?.listen ?? []) ports.set(port + '/' + protocol, [port, protocol]);
    }
    const listed = [...ports.keys()].sort().join();
    if (listed === sent) return;
    sent = listed;
    sending = true;
    try {
      await call('system', firewall, '/com/lantharos/Firewall1', firewall, 'SetExtensionPorts', 'a(qs)', [[...ports.values()]],
        { interactive: true, noAutoStart: true, timeout: 120000 });
    } catch (error) {
      console.warn("Couldn't update extension ports: " + (error as Error).message);
    } finally {
      sending = false;
      void sync();
    }
  }

  function changed(online: boolean) {
    present = online;
    sent = null;
    void sync();
  }

  manager.watch(sync);
  subscribe('system', { sender: dbus, path: '/org/freedesktop/DBus', interface: dbus, member: 'NameOwnerChanged' },
    ({ args }) => { if (args[0] === firewall) changed(!!args[2]); });
  void call<[boolean]>('system', dbus, '/org/freedesktop/DBus', dbus, 'NameHasOwner', 's', [firewall])
    .then(([online]) => changed(online), error => console.warn("Couldn't find the firewall: " + (error as Error).message));
}
