import { symbol, type AppInfo } from "@lantharos/adler";

import type { Icon } from "./item.ts";

export const symbolIcon = (name: string): Icon => ({ src: symbol(name), symbolic: true });

export const appIcon = (app: AppInfo): Icon => (app.icon ? { src: app.icon, symbolic: false } : symbolIcon("application-x-executable"));
