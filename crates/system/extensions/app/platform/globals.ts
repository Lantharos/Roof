import { after, cancel, natives, runAs } from './native.ts';

const write = (level: string) => (...parts: unknown[]) =>
  natives.log(`${level}${parts.map(part => typeof part === 'string' ? part : part instanceof Error ? `${part.message}\n${part.stack}` : JSON.stringify(part)).join(' ')}`);

const owned = (fired: () => void) => {
  const owner = natives.owner();
  return () => runAs(owner, fired);
};

const intervals = new Map<number, number>();
let nextInterval = 1;

Object.assign(globalThis, {
  console: { log: write(''), info: write(''), debug: write(''), warn: write('warning: '), error: write('error: ') },
  setTimeout: (fired: () => void, milliseconds = 0) => after(milliseconds, owned(fired)),
  clearTimeout: (id: number) => cancel(id),
  setInterval: (fired: () => void, milliseconds = 0) => {
    const id = nextInterval++;
    const run = owned(fired);
    const again = () => intervals.set(id, after(milliseconds, () => {
      again();
      run();
    }));
    again();
    return id;
  },
  clearInterval: (id: number) => {
    const timer = intervals.get(id);
    if (timer !== undefined) cancel(timer);
    intervals.delete(id);
  },
});

class Utf8Encoder {
  readonly encoding = 'utf-8';

  encode(text = ''): Uint8Array {
    const bytes: number[] = [];
    for (const character of text) {
      const point = character.codePointAt(0)!;
      if (point < 0x80) bytes.push(point);
      else if (point < 0x800) bytes.push(0xc0 | point >> 6, 0x80 | point & 63);
      else if (point < 0x10000) bytes.push(0xe0 | point >> 12, 0x80 | point >> 6 & 63, 0x80 | point & 63);
      else bytes.push(0xf0 | point >> 18, 0x80 | point >> 12 & 63, 0x80 | point >> 6 & 63, 0x80 | point & 63);
    }
    return new Uint8Array(bytes);
  }
}

class Utf8Decoder {
  readonly encoding = 'utf-8';

  decode(bytes?: ArrayBufferView | ArrayBuffer): string {
    if (!bytes) return '';
    const view = bytes instanceof ArrayBuffer ? new Uint8Array(bytes) : new Uint8Array(bytes.buffer, bytes.byteOffset, bytes.byteLength);
    let text = '';
    for (let index = 0; index < view.length;) {
      const first = view[index++]!;
      const extra = first >= 0xf0 ? 3 : first >= 0xe0 ? 2 : first >= 0xc0 ? 1 : 0;
      let point = extra ? first & (0x3f >> extra) : first;
      for (let count = 0; count < extra; count++) point = point << 6 | (view[index++]! & 63);
      text += String.fromCodePoint(point);
    }
    return text;
  }
}

if (!('TextEncoder' in globalThis)) Object.assign(globalThis, { TextEncoder: Utf8Encoder, TextDecoder: Utf8Decoder });
