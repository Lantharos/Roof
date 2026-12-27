import { createMemo, launching, motion } from "@lantharos/adler";

import { bare } from "./groups.ts";

export const opening = createMemo(() => new Set(motion() === "full" ? launching().map(bare) : []));
