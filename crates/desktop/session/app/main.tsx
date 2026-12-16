import { render } from "@lantharos/adler";

import { followScheme } from "../../../../app/scheme.ts";
import { Dialog } from "./dialog.tsx";
import { desktop, session } from "./feeds.ts";

followScheme(desktop);

render(() => (
  <view class="w-full h-full items-center justify-center bg-lightbox starting:opacity-0">
    {() => {
      const found = session();
      return found && <Dialog session={found} />;
    }}
  </view>
));
