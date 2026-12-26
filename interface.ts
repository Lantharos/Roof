import { tailwind } from "@lantharos/adler/tailwind";

import { palette } from "./app/look/palette.ts";

const [folder, out, ...entries] = process.argv.slice(2);

const result = await Bun.build({
  entrypoints: (entries.length ? entries : ["main"]).map((entry) => `${folder}/app/${entry}.tsx`),
  outdir: out,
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
