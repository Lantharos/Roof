import { tw, withScheme } from "@lantharos/adler";

import { privacy as entries } from "../feeds.ts";
import { opened } from "../panels/frame/panel.ts";
import { privacy, PrivacyPanel } from "../panels/privacy/privacy.tsx";

const SEEING = "#33d17a";
const HEARING = "#ff9f0a";

const button = tw("group size-7 flex items-center justify-center rounded-lg hover:bg-hover active:bg-pressed");
const openButton = tw("group size-7 flex items-center justify-center rounded-lg bg-pressed");

function seen(): boolean {
  return (entries() ?? []).some((entry) => entry.uses.some((used) => used !== "microphone"));
}

export function Privacy() {
  return () =>
    (entries()?.length ?? 0) > 0 && (
      <view style={() => (opened(privacy) ? openButton : button)} onClick={privacy.toggle} onHover={privacy.pointing}>
        <view class="group-active:squeeze">
          <view style={() => ({ width: 8, height: 8, radius: 4, background: seen() ? SEEING : HEARING })} />
        </view>
        {withScheme(null, () => () => privacy.shown() && <PrivacyPanel />)}
      </view>
    );
}
