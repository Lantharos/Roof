import { createEffect, setScheme, type Accessor } from "@lantharos/adler";

export function followScheme(desktop: Accessor<{ dark: boolean } | undefined>) {
  createEffect(() => setScheme(desktop()?.dark ? "dark" : "light"));
}
