import { app, createSignal, feed, launch, post, spawn } from "@lantharos/adler";
import { t } from "../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { allowed } from "../start/search/access.ts";
import type { File } from "./state.ts";

interface Details { serial: number; apps: string[]; eject: boolean; empty: boolean }
const response = feed<Details>("desktop-context");
let serial = 0;

export function fileActions(current: () => File, output: number, selected: () => string[]) {
  const [confirm, show] = createSignal(false);
  let request = 0;
  function load() {
    request = ++serial;
    post("desktop-context", { serial: request, uris: selected(), group: current().group });
  }
  function entries(): MenuEntry[] {
    const file = current();
    const details = response();
    if (!details || details.serial !== request) return [];
    const apps = details.apps.filter(allowed).map(app).filter(entry => entry.launchable);
    if (apps.length) return [{
      label: t("desktop-icons-open-with"),
      children: () => apps.map(entry => ({
        label: entry.name,
        icon: entry.icon ? { src: entry.icon, symbolic: false } : null,
        run: () => launch(entry.id, selected()),
      })),
    }];
    if (file.kind === "user-trash") return [{ label: t("desktop-icons-empty-trash"), enabled: !details.empty, run: () => show(true) }];
    if (file.group !== "drives" && file.group !== "network") return [];
    return [{ label: t(details.eject ? "desktop-icons-eject" : "home-disconnect"),
      run: () => spawn("gio", "mount", details.eject ? "-e" : "-u", file.uri) }];
  }
  const close = () => show(false);
  function dialog() {
    if (!confirm()) return;
    return <layer class="relative w-full h-full items-center justify-center" place={() => ({
      output, level: "overlay", anchor: ["top", "bottom", "left", "right"],
      width: 0, height: 0, exclusiveZone: -1, keyboard: "exclusive",
    })} onKey={key => { if (key.key === "Escape") close(); }}>
      <view class="absolute inset-0" onClick={close} />
      <view class="flex-col gap-3 p-5 rounded-3xl glass bg-glass text-ink">
        <view class="text-lg font-semibold">{t("desktop-icons-empty-trash-title")}</view>
        <view class="text-sm text-quiet">{t("desktop-icons-empty-trash-detail")}</view>
        <view class="justify-end gap-2 text-sm">
          <view class="rounded-full hover:bg-fill-12 px-3 py-2" onClick={close}>{t("home-cancel")}</view>
          <view class="rounded-full hover:bg-fill-12 px-3 py-2 text-danger" onClick={() => {
            close();
            spawn("gio", "trash", "--empty");
          }}>{t("desktop-icons-empty-trash")}</view>
        </view>
      </view>
    </layer>;
  }
  return { load, entries, dialog };
}
