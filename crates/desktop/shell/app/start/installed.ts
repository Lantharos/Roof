import { apps, createMemo } from "@lantharos/adler";
import { allowed } from "./search/access.ts";

export const installed = createMemo(() => apps().filter((entry) => entry.launchable && allowed(entry.id)));
