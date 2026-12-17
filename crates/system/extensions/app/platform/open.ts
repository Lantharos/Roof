import { spawn } from './process.ts';

export const openUri = (uri: string) => spawn({ argv: ['xdg-open', uri] });

export const openSettings = (page: string) => spawn({ argv: ['gio', 'open', `kestrel-settings:${page}`] });
