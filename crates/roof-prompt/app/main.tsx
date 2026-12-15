import { render } from "@lantharos/adler";

import { followScheme } from "../../../app/scheme.ts";
import { desktop, prompt } from "./feeds.ts";
import { Access } from "./access.tsx";
import { Capture } from "./capture.tsx";
import { Shortcuts } from "./shortcuts.tsx";

followScheme(desktop);

render(() => (
  <view class="w-full h-full items-center justify-center bg-lightbox starting:opacity-0">
    {() => {
      const shown = prompt();
      if (shown?.kind === "shortcuts") return <Shortcuts prompt={shown} />;
      if (shown?.kind === "access") return <Access prompt={shown} />;
      return shown?.kind === "capture" && <Capture prompt={shown} />;
    }}
  </view>
));
