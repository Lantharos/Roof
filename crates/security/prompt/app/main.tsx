import { Mount } from "./permissions/mount.tsx";
import { Launcher } from "./portal/launcher.tsx";
import { render, tw } from "@lantharos/adler";

import { followScheme } from "../../../../app/look/scheme.ts";
import { desktop, prompt, type Prompt } from "./feeds.ts";
import { Administrator } from "./administrator.tsx";
import { Access } from "./access.tsx";
import { Capture } from "./capture/capture.tsx";
import { Review } from "./review.tsx";
import { Crash } from "./crash.tsx";
import { Headset } from "./headset.tsx";
import { Pick } from "./pick.tsx";
import { Account } from "./portal/account.tsx";
import { Apps } from "./portal/apps.tsx";
import { Usb } from "./portal/usb.tsx";
import { Wallpaper } from "./portal/wallpaper.tsx";
import { Print, TurnPages } from "./print/print.tsx";
import { Keyring } from "./keyring/keyring.tsx";
import { Polkit } from "./polkit/polkit.tsx";
import { AllowShortcuts } from "./shortcuts/consent.tsx";
import { Inhibit } from "./shortcuts/inhibit.tsx";
import { RecordShortcuts } from "./shortcuts/record.tsx";
import { Drive } from "./permissions/drive.tsx";
import { Firewall } from "./permissions/firewall.tsx";
import { Location } from "./permissions/location.tsx";
import { Tandem } from "./permissions/tandem.tsx";
import { Credentials } from "./permissions/credentials.tsx";
import { WindowCapture } from "./permissions/windows.tsx";

followScheme(desktop);

const dimmed = tw("w-full h-full items-center justify-center bg-lightbox starting:opacity-0");
const picking = tw("w-full h-full");

function Shown(props: { prompt: Prompt }) {
  const { prompt: shown } = props;
  switch (shown.kind) {
    case "administrator":
      return <Administrator kiosk={shown.kiosk} />;
    case "pick":
      return <Pick />;
    case "shortcuts":
      return <Inhibit prompt={shown} />;
    case "bind-shortcuts":
      return <AllowShortcuts prompt={shown} />;
    case "record-shortcuts":
      return <RecordShortcuts prompt={shown} />;
    case "changes":
    case "machine":
      return <Review prompt={shown} />;
    case "access":
      return <Access prompt={shown} />;
    case "capture":
      return <Capture prompt={shown} />;
    case "mount":
      return <Mount prompt={shown} />;
    case "credentials":
      return <Credentials prompt={shown} />;
    case "polkit":
      return <Polkit prompt={shown} />;
    case "keyring":
      return <Keyring prompt={shown} />;
    case "launcher":
      return <Launcher prompt={shown} />;
    case "account":
      return <Account prompt={shown} />;
    case "apps":
      return <Apps prompt={shown} />;
    case "usb":
      return <Usb prompt={shown} />;
    case "wallpaper":
      return <Wallpaper prompt={shown} />;
    case "print":
      return <Print prompt={shown} />;
    case "turn-pages":
      return <TurnPages printer={shown.printer} />;
    case "headset":
      return <Headset prompt={shown} />;
    case "crash":
      return <Crash prompt={shown} />;
    case "window-capture":
      return <WindowCapture prompt={shown} />;
    case "tandem":
      return <Tandem prompt={shown} />;
    case "drive":
      return <Drive prompt={shown} />;
    case "location":
      return <Location prompt={shown} />;
    case "firewall":
      return <Firewall prompt={shown} />;
  }
}

render(() => (
  <view style={() => (prompt()?.kind === "pick" ? picking : dimmed)}>
    {() => {
      const shown = prompt();
      return shown && <Shown prompt={shown} />;
    }}
  </view>
));
