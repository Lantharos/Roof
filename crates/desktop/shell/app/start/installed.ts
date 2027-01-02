import { createMemo } from "@lantharos/adler";
import { apps } from "@lantharos/adler/shell";
import { allowed } from "./search/access.ts";

export const installed = createMemo(() => apps().filter((entry) => entry.launchable && allowed(entry.id)));
