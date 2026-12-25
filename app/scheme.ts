import { batch, createEffect, setHighContrast, setScheme, setTextScale, type Accessor } from "@lantharos/adler";

export interface Look {
  dark: boolean;
  highContrast: boolean;
  textScale: number;
}

export function followScheme(desktop: Accessor<Look | undefined>) {
  createEffect(() => {
    const look = desktop();
    batch(() => {
      setScheme(look?.dark ? "dark" : "light");
      setHighContrast(look?.highContrast ?? false);
      setTextScale(look?.textScale ?? 1);
    });
  });
}
