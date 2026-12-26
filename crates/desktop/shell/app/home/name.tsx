import { createSignal, spawn, untrack } from "@lantharos/adler";
import { accent } from "../../../../../app/look/accent.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { editor, Entry } from "../text/entry.tsx";
import { remember, renamed } from "./places.ts";
import { home, type File } from "./state.ts";
import { isEnter } from "../../../../../app/input/keys.ts";

const uriName = (name: string) => encodeURIComponent(name).replace(/%(24|26|2B|2C|3A|3D|40)/g, decodeURIComponent);

export function naming(output: number) {
  const [file, show] = createSignal<File | { point: [number, number] } | undefined>(undefined);
  const close = () => show(undefined);
  function dialog() {
    const item = file();
    const folder = untrack(() => home()?.files?.folder);
    if (!item || !folder) return null;
    const fields = editor();
    const fresh = "point" in item;
    const initial = fresh ? "" : item.name;
    const [name, set] = createSignal(initial);
    const valid = () => name().trim() && name() !== "." && name() !== ".." && !name().includes("/") &&
      !home()?.files?.entries.some(other => other.name === name() && other.group === "files");
    const accept = () => {
      if (!valid()) return;
      const uri = folder + "/" + uriName(name());
      if ("point" in item) {
        const [x, y] = item.point;
        remember([uri], { output, x, y });
        spawn("gio", "mkdir", "-p", "--", uri);
      } else {
        renamed(item.uri, uri);
        spawn("gio", "rename", "--", item.uri, name());
      }
      close();
    };
    return <layer class="relative w-full h-full items-center justify-center" place={() => ({
      output, level: "overlay", anchor: ["top", "bottom", "left", "right"],
      width: 0, height: 0, exclusiveZone: -1, keyboard: "exclusive",
    })} onKey={key => {
      if (key.key === "Escape") close();
      else if (isEnter(key)) accept();
      else fields.key(key);
    }}>
      <view class="absolute inset-0" onClick={close} />
      <view class="w-[360px] flex-col glass bg-glass rounded-3xl p-5 gap-3 text-ink">
        <view class="text-lg font-semibold">{t(fresh ? "home-new-folder" : "home-rename")}</view>
        <Entry selectOnOpen={!fresh} node={() => ({ type: "entry", text: initial, placeholder: t("home-name") })} edit={fields} change={set} />
        <view class="justify-end gap-1">
          <view class="rounded-full px-4 py-2 hover:bg-fill-12 text-sm" onClick={close}>{t("home-cancel")}</view>
          <view class="rounded-full px-4 py-2 text-sm" style={() => ({
            background: accent.button, color: accent.onButton, opacity: valid() ? 1 : 0.5,
          })} onClick={accept}>{t("home-done")}</view>
        </view>
      </view>
    </layer>;
  }
  return { dialog, show };
}
