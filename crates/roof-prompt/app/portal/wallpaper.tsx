import { post } from "@lantharos/adler";

import { Dialog } from "../dialog.tsx";
import { preview, type WallpaperPrompt } from "../feeds.ts";
import { named } from "./rows.tsx";

export function Wallpaper(props: { prompt: WallpaperPrompt }) {
  const { prompt } = props;
  const answer = (confirmed: boolean) => post("answer", { confirmed });
  return (
    <Dialog
      icon="preferences-desktop-wallpaper"
      title="Set as your wallpaper?"
      description={`${named(prompt.appId).subject} wants to set it for light and dark style and the lock screen.`}
      choices={[
        { label: "Cancel", pick: () => answer(false) },
        { label: "Set wallpaper", pick: () => answer(true) },
      ]}
    >
      <view class="w-full h-[215px] rounded-[14px] bg-fill-7 overflow-hidden">
        {() => {
          const shown = preview();
          return shown ? <image class="w-full h-full starting:opacity-0" src={shown} fit="cover" /> : null;
        }}
      </view>
    </Dialog>
  );
}
