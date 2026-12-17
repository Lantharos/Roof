import { createSignal, feed, symbol } from "@lantharos/adler";
import { accent } from "../../../../../app/accent.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/palette.ts";
import { editor, Entry } from "../extensions/views/text.tsx";
import { Preview, requestPreviews } from "./previews.tsx";
import { MenuAnchor, type MenuAt } from "../panels/quick/anchor.tsx";
import { apply, change, display, home, type Theme } from "./state.ts";

type Edit = { action: "create" | "rename" | "delete" | "duplicate"; theme?: Theme };
const page = 4;
const defaults = feed<Theme["settings"]>("theme-defaults");

function wallpaper(theme: Theme) {
  const base = defaults()!;
  const dark = (theme.settings.scheme ?? base.scheme) === "prefer-dark";
  const key = dark ? "wallpaper-dark" : "wallpaper";
  return String(theme.settings[key] ?? base[key] ?? "");
}

function Name({ item, close }: { item: Edit; close: () => void }) {
  const fields = editor();
  const { action, theme } = item;
  const deleting = action === "delete";
  const initial = action === "duplicate" ? t("home-theme-copy", { name: theme!.name }) : theme?.name ?? "";
  const [name, set] = createSignal(initial);
  const valid = () => name().trim().length > 0 && name().trim().length <= 80;
  function accept() {
    if (!valid()) return;
    change("theme", { action, id: theme?.id, name: name().trim() });
    close();
  }
  return <layer class="relative w-full h-full items-center justify-center" place={() => ({
    output: display()!.id, level: "overlay", anchor: ["top", "bottom", "left", "right"],
    width: 0, height: 0, exclusiveZone: -1, keyboard: "exclusive",
  })} onKey={key => {
    if (key.key === "Escape") close();
    else if (key.key === "Return") accept();
    else fields.key(key);
  }}>
    <view class="absolute inset-0" onClick={close} />
    <view class="w-[360px] flex-col glass bg-glass rounded-3xl p-5 gap-3 text-ink">
      <view class="text-lg font-semibold truncate">{deleting ? initial : t("home-theme-name")}</view>
      {!deleting && <Entry selectOnOpen={action === "rename"} node={() => ({ type: "entry", text: initial, placeholder: t("home-name") })} edit={fields} change={set} />}
      <view class="justify-end gap-1">
        <view class="rounded-full px-4 py-2 hover:bg-fill-12 text-sm" onClick={close}>{t("home-cancel")}</view>
        <view class="rounded-full px-4 py-2 text-sm" onClick={accept}
          style={() => ({ background: accent.button, color: accent.onButton, opacity: valid() ? 1 : 0.5 })}>
          {t(deleting ? "home-theme-confirm" : "home-done")}
        </view>
      </view>
    </view>
  </layer>;
}

export function Themes() {
  const [editing, edit] = createSignal<Edit | null>(null);
  const [offset, scroll] = createSignal(0);
  const listed = () => home()?.themes ?? [];
  const first = () => Math.min(offset(), Math.max(0, listed().length - page));
  const [menu, show] = createSignal<(MenuAt & { id: string }) | null>(null);
  const visible = () => defaults() ? listed().slice(first(), first() + page) : [];
  requestPreviews(() => visible().map(wallpaper));
  function preview(theme: Theme) {
    return <view class="flex-col items-center w-[114px] p-1 gap-1 rounded-xl hover:bg-fill-12"
      onClick={() => apply(theme.settings)} onMenu={(x, y) => show({ x, y, id: theme.id, entries: () => [
        { label: t("desktop-icons-duplicate"), run: () => edit({ action: "duplicate", theme }) },
        ...(theme.user ? [
          { label: t("home-theme-update"), run: () => change("theme", { action: "update", id: theme.id, name: theme.name }) },
          { label: t("home-rename"), run: () => edit({ action: "rename", theme }) },
          { label: t("home-theme-delete"), run: () => edit({ action: "delete", theme }) },
        ] : []),
      ] })}>
      <view class="rounded-lg overflow-hidden"><Preview path={wallpaper(theme)} width={106} height={54} /></view>
      <view class="text-[13px] text-ink truncate">{theme.name}</view>
      {() => {
        const at = menu();
        return at?.id === theme.id && <MenuAnchor at={at} close={() => show(null)} />;
      }}
    </view>;
  }
  function arrow(step: number) {
    const active = () => step < 0 ? first() > 0 : first() + page < listed().length;
    return <view class="size-8 items-center justify-center rounded-full hover:bg-fill-12" style={() => ({ opacity: active() ? 1 : 0 })}
      onClick={() => { if (active()) scroll(first() + step); }}>
      <image class="size-4" src={symbol(step < 0 ? "go-previous" : "go-next")} fit="contain" tint={palette.ink} />
    </view>;
  }
  return <view class="flex-col items-center gap-1">
    <view class="items-center gap-2">
      {arrow(-1)}
      {() => visible().map(preview)}
      {arrow(1)}
    </view>
    <view class="items-center gap-2">
      <view class="rounded-full px-3 py-2 text-[13px] font-medium bg-fill-12 hover:bg-fill-20" onClick={() => {
        if (!home()?.themeSaving) edit({ action: "create" });
      }}>{t("home-save-theme")}</view>
      {() => home()?.themeError && <view class="text-xs text-quiet">{t("home-theme-error")}</view>}
    </view>
    {() => {
      const item = editing();
      return item && <Name item={item} close={() => { scroll(listed().length); edit(null); }} />;
    }}
  </view>;
}
