import { sync } from './native.ts';

export const openUri = (uri: string) => sync<null>('open', uri);

export const openSettings = (page: string) => openUri(`luft-settings:${page}`);
