import { post } from "@lantharos/adler/shell";

import { t } from "../../../../../app/i18n/index.ts";
import { Dialog } from "../dialog.tsx";
import { preview, type WallpaperPrompt } from "../feeds.ts";
import { named } from "./rows.tsx";

export function Wallpaper(props: { prompt: WallpaperPrompt }) {
  const { prompt } = props;
  const answer = (confirmed: boolean) => post("answer", { confirmed });
  return (
    <Dialog
      icon="preferences-desktop-wallpaper"
      title={t("portal-wallpaper-title")}
      description={t("portal-wallpaper-description", { appName: named(prompt.appId).subject })}
      choices={[
        { label: t("portal-cancel"), pick: () => answer(false) },
        { label: t("portal-wallpaper-set"), pick: () => answer(true) },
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
