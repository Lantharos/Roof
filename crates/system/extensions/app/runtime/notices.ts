import { sync } from '../platform/native.ts';
import { call, subscribe } from '../platform/dbus.ts';

const NOTIFICATIONS = 'org.freedesktop.Notifications';
const NOTIFICATIONS_PATH = '/org/freedesktop/Notifications';
const ICON = 'application-x-addon-symbolic';

const opened = new Map<number, () => void>();
let following = false;

function follow(): void {
  if (following) return;
  following = true;
  subscribe('session', { interface: NOTIFICATIONS, member: 'ActionInvoked', path: NOTIFICATIONS_PATH }, ({ args: [id] }) => opened.get(id as number)?.());
  subscribe('session', { interface: NOTIFICATIONS, member: 'NotificationClosed', path: NOTIFICATIONS_PATH }, ({ args: [id] }) => opened.delete(id as number));
}

async function notify(title: string, body: string, activated: () => void): Promise<void> {
  follow();
  const [id] = await call<[number]>('session', NOTIFICATIONS, NOTIFICATIONS_PATH, NOTIFICATIONS, 'Notify', 'susssasa{sv}i',
    ['Luft', 0, ICON, title, body, ['default', ''], {}, -1]);
  opened.set(id, activated);
}

export function noticeTurnedOff(name: string, kind: 'error' | 'crash', openSettings: () => void): void {
  const [title, body] = sync<[string, string]>('turnedOff', [name, kind]);
  void notify(title, body, openSettings);
}
