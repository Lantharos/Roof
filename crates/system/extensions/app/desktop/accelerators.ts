import { watchDconf } from '../platform/dconf.ts';
import { sync } from '../platform/native.ts';

const SCHEMAS = [
  'org.gnome.desktop.wm.keybindings',
  'com.lantharos.luft.keybindings',
  'org.gnome.mutter.keybindings',
  'org.gnome.mutter.wayland.keybindings',
  'com.lantharos.luft.media-keys',
];
const MODIFIERS: Record<string, string> = {
  ctrl: 'ctrl', control: 'ctrl', primary: 'ctrl', shift: 'shift', alt: 'alt', mod1: 'alt',
  super: 'super', mod4: 'super', logo: 'super', meta: 'meta', hyper: 'hyper',
};
const TYPING_MODIFIERS = new Set(['shift', 'mod2', 'lock']);
const EDITING_LETTERS = new Set(['a', 'c', 'v', 'x', 'y', 'z']);
const EDITING_KEYS = new Set(['left', 'right', 'up', 'down', 'home', 'end', 'page_up', 'page_down', 'prior', 'next', 'backspace', 'delete',
  'insert', 'tab', 'return', 'escape', 'space', 'f4']);
const BARE_KEY = /^(f\d{1,2}|kp_.+)$/;
const LABEL_ORDER = ['super', 'ctrl', 'alt', 'shift', 'meta', 'hyper'];
const LABELS: Record<string, string> = { super: 'Super', ctrl: 'Ctrl', alt: 'Alt', shift: 'Shift', meta: 'Meta', hyper: 'Hyper' };

interface Parsed { modifiers: string[]; key: string }

function parse(accelerator: string): Parsed {
  const modifiers = [...accelerator.matchAll(/<([^>]+)>/g)].map(match => MODIFIERS[match[1]!.toLowerCase()] ?? match[1]!.toLowerCase());
  return { modifiers: [...new Set(modifiers)].sort(), key: accelerator.replace(/<[^>]+>/g, '') };
}

export function canonical(accelerator: string): string {
  const { modifiers, key } = parse(accelerator);
  return [...modifiers, key.toLowerCase()].join('+');
}

export function label(accelerator: string): string {
  const { modifiers, key } = parse(accelerator);
  const name = key.length === 1 ? key.toUpperCase() : key.charAt(0).toUpperCase() + key.slice(1);
  return [...LABEL_ORDER.filter(modifier => modifiers.includes(modifier)).map(modifier => LABELS[modifier]!), name].join('+');
}

export function claimable(accelerator: string): boolean {
  const { modifiers, key } = parse(accelerator);
  const held = modifiers.filter(modifier => !TYPING_MODIFIERS.has(modifier));
  const name = key.toLowerCase();
  if (!name) return false;
  if (!held.length) return BARE_KEY.test(name);
  if (held.length === 1 && held[0] === 'ctrl' && EDITING_LETTERS.has(name)) return false;
  return !(held.every(modifier => modifier === 'ctrl' || modifier === 'alt') && EDITING_KEYS.has(name));
}

let reserved: ReadonlySet<string> | undefined;

function readReserved(): ReadonlySet<string> {
  const bound = sync<string[]>('boundAccelerators', SCHEMAS);
  return new Set(bound.filter(accelerator => accelerator.includes('<') || accelerator.length > 1).map(canonical));
}

export function reservedAccelerators(): ReadonlySet<string> {
  return reserved ??= readReserved();
}

export function watchReserved(changed: () => void): () => void {
  return watchDconf(() => {
    const next = readReserved();
    const before = reservedAccelerators();
    if (next.size === before.size && [...next].every(accelerator => before.has(accelerator))) return;
    reserved = next;
    changed();
  });
}
