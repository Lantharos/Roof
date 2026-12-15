import { createEffect, quit, render } from "@lantharos/adler";

import { followScheme } from "../../../app/scheme.ts";
import { Dialog } from "./dialog.tsx";
import { desktop, finished, session } from "./feeds.ts";

followScheme(desktop);
createEffect(() => {
  if (finished()) quit();
});

render(() => (
  <view class="w-full h-full items-center justify-center bg-lightbox starting:opacity-0">
    {() => {
      const found = session();
      return found && <Dialog session={found} />;
    }}
  </view>
));
