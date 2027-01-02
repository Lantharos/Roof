import { createMemo, motion } from "@lantharos/adler";
import { launching } from "@lantharos/adler/shell";

import { bare } from "./groups.ts";

export const opening = createMemo(() => new Set(motion() === "full" ? launching().map(bare) : []));
