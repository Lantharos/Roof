import { tailwind } from "@lantharos/adler/tailwind";

const result = await Bun.build({
  entrypoints: ["app/main.tsx"],
  outdir: process.argv[2],
  format: "iife",
  target: "browser",
  minify: true,
  plugins: [
    tailwind({
      colors: {
        surface: "#16161a",
        raised: "#ffffff14",
        lifted: "#ffffff1f",
        pressed: "#ffffff29",
        ink: "#f2f2f5",
        quiet: "#9a9aa3",
        accent: "#7aa2ff",
      },
    }),
  ],
});
if (!result.success) {
  for (const log of result.logs) console.error(log);
  process.exit(1);
}
