import { createSignal, tw } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import type { CapturePrompt } from "../feeds.ts";
import { Glyph, Row } from "../portal/rows.tsx";

const KEYBOARD = 1;
const POINTER = 2;
const TOUCHSCREEN = 4;

const DEVICES = [
  { type: KEYBOARD, icon: "input-keyboard", title: "screen-share-device-keyboard" },
  { type: POINTER, icon: "input-mouse", title: "screen-share-device-pointer" },
  { type: TOUCHSCREEN, icon: "tablet", title: "screen-share-device-touchscreen" },
] as const;

const heading = tw("pb-1 text-[13px] font-medium text-subtle");

function Toggle(props: { icon: string; title: string; subtitle?: string; on: () => boolean; flip: () => void }) {
  return <Row picture={<Glyph name={props.icon} />} title={props.title} subtitle={props.subtitle} chosen={props.on} checks filled onClick={props.flip} />;
}

/** The choices beside what to share: which devices an app may use, the clipboard, and whether to remember. */
export function captureChoices(prompt: CapturePrompt, appName: string) {
  const offered = DEVICES.filter((device) => prompt.devices & device.type);
  const [devices, setDevices] = createSignal(0);
  const [clipboard, setClipboard] = createSignal(false);
  const [remember, setRemember] = createSignal(prompt.remember ?? true);
  const flipDevice = (type: number) => setDevices(devices() ^ type);
  const view = (
    <view class="flex-col gap-3">
      {offered.length > 0 && (
        <view class="flex-col gap-1">
          <view style={heading}>{t("screen-share-devices")}</view>
          {offered.map((device) => (
            <Toggle icon={device.icon} title={t(device.title)} on={() => (devices() & device.type) !== 0} flip={() => flipDevice(device.type)} />
          ))}
        </view>
      )}
      {(prompt.clipboard || prompt.remember !== null) && (
        <view class="flex-col gap-1">
          {prompt.clipboard && (
            <Toggle
              icon="edit-paste"
              title={t("screen-share-clipboard")}
              subtitle={t("screen-share-clipboard-description")}
              on={clipboard}
              flip={() => setClipboard(!clipboard())}
            />
          )}
          {prompt.remember !== null && (
            <Toggle
              icon="document-open-recent"
              title={t("screen-share-remember")}
              subtitle={t("screen-share-remember-description", { appName })}
              on={remember}
              flip={() => setRemember(!remember())}
            />
          )}
        </view>
      )}
    </view>
  );
  return {
    view,
    devicesChosen: () => offered.length === 0 || devices() !== 0,
    answered: () => ({ devices: devices(), clipboard: clipboard(), remember: remember() }),
  };
}
