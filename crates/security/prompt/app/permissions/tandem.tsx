import { createSignal, post, symbol } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import { Dialog } from "../dialog.tsx";
import type { TandemPrompt } from "../feeds.ts";

const COPY = {
  window: { title: "tandem-window-request", description: "tandem-window-description", icon: "focus-windows" },
  private: { title: "tandem-private-request", description: "tandem-private-description", icon: "focus-windows" },
  see: { title: "tandem-see-request", description: "tandem-see-description", icon: "focus-windows" },
  use: { title: "tandem-use-request", description: "tandem-use-description", icon: "input-mouse" },
} as const;

export function Tandem(props: { prompt: TandemPrompt }) {
  const copy = COPY[props.prompt.level];
  const answer = (choice: "deny" | "always" | "until-quit") => post("answer", { answer: choice });
  const [details, showDetails] = createSignal(false);
  const app = props.prompt.app;
  const choices = [
    { label: t("tandem-deny"), pick: () => answer("deny") },
    { label: t("tandem-until-quit"), pick: () => answer("until-quit"), suggested: true },
    ...(app && !props.prompt.window ? [{ label: t("tandem-always"), pick: () => answer("always") }] : []),
  ];
  const back = [{ label: t("context-menu-back"), pick: () => showDetails(false) }];
  return (
    <Dialog
      picture={
        <view class="flex items-center justify-between mb-2">
          <view class="size-11 items-center justify-center rounded-[14px] bg-hover">
            <image class="size-[22px]" src={symbol(copy.icon)} fit="contain" tint={palette.ink} />
          </view>
          {() => app && !details() ? (
            <view class="h-8 px-3 justify-center rounded-full hover:bg-fill-14 active:bg-fill-20" onClick={() => showDetails(true)}>
              <view class="text-sm text-muted">{t("alert-details")}</view>
            </view>
          ) : null}
        </view>
      }
      title={app ? t("tandem-request", { app: app.split("/").at(-1)! }) : t(copy.title)}
      options={<view class="text-sm text-muted">{() => details() ? app : props.prompt.window ? t("tandem-window-description", { window: props.prompt.window }) : t(copy.description)}</view>}
      size="report"
      preferred={1}
      takesKey={(key) => {
        if (!details() || (key.key !== "Return" && key.key !== "KP_Enter")) return false;
        showDetails(false);
        return true;
      }}
      choices={() => details() ? back : choices}
    />
  );
}
