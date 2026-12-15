import { render, tw } from "@lantharos/adler";

import { followScheme } from "../../../app/scheme.ts";
import { desktop, prompt } from "./feeds.ts";
import { Access } from "./access.tsx";
import { Capture } from "./capture.tsx";
import { Pick } from "./pick.tsx";
import { Shortcuts } from "./shortcuts.tsx";

followScheme(desktop);

const dimmed = tw("w-full h-full items-center justify-center bg-lightbox starting:opacity-0");
const picking = tw("w-full h-full");

render(() => (
  <view style={() => (prompt()?.kind === "pick" ? picking : dimmed)}>
    {() => {
      const shown = prompt();
      if (shown?.kind === "pick") return <Pick />;
      if (shown?.kind === "shortcuts") return <Shortcuts prompt={shown} />;
      if (shown?.kind === "access") return <Access prompt={shown} />;
      return shown?.kind === "capture" && <Capture prompt={shown} />;
    }}
  </view>
));
