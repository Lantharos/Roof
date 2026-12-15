import { render } from "@lantharos/adler";

import { followScheme } from "../../../app/scheme.ts";
import { desktop, prompt } from "./feeds.ts";
import { Shortcuts } from "./shortcuts.tsx";

followScheme(desktop);

render(() => (
  <view class="w-full h-full items-center justify-center bg-lightbox starting:opacity-0">
    {() => {
      const shown = prompt();
      return shown?.kind === "shortcuts" && <Shortcuts prompt={shown} />;
    }}
  </view>
));
