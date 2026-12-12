import { tailwind } from "@lantharos/adler/tailwind";

import { palette } from "./app/palette.ts";

const result = await Bun.build({
  entrypoints: [`${process.argv[2]}/app/main.tsx`],
  outdir: process.argv[3],
  format: "iife",
  target: "browser",
  minify: true,
  plugins: [
    tailwind({ colors: palette }),
  ],
});
if (!result.success) {
  for (const log of result.logs) console.error(log);
  process.exit(1);
}
