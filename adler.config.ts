import { defineConfig } from "@lantharos/adler/config";

import { palette } from "./app/look/palette.ts";

export default defineConfig({ tailwind: { colors: palette } });
