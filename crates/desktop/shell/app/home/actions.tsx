import { app, createSignal, feed, launch, post, spawn, tw, type Key } from "@lantharos/adler";
import { t } from "../../../../../app/i18n/index.ts";
import type { MenuEntry } from "../../../../../app/menu/entries.ts";
import { AlertView } from "../overlays/alerts/view.tsx";
import { allowed } from "../start/search/access.ts";
import type { File } from "./state.ts";

interface Details { serial: number; apps: string[]; eject: boolean; empty: boolean }
const response = feed<Details>("desktop-context");
let serial = 0;
const card = tw("w-[360px] flex-col gap-5 p-5 rounded-3xl glass bg-glass-deep border border-ink/10");

export function fileActions(current: () => File, output: number, selected: () => string[]) {
  const [confirm, show] = createSignal(false);
  let request = 0;
  function load() {
    request = ++serial;
    post("desktop-context", { serial: request, uris: selected(), group: current().group });
  }
  function entries(): MenuEntry[] {
    const file = current();
    const details = response()?.serial === request ? response() : undefined;
    if (file.group === "files") {
      const apps = details?.apps.filter(allowed).map(app).filter(entry => entry.launchable) ?? [];
      return [{
        label: t("desktop-icons-open-with"),
        enabled: apps.length > 0,
        children: () => apps.map(entry => ({
          label: entry.name,
          icon: entry.icon ? { src: entry.icon, symbolic: false } : null,
          run: () => launch(entry.id, selected()),
        })),
      }];
    }
    if (file.kind === "user-trash") return [{ label: t("desktop-icons-empty-trash"), enabled: details?.empty === false, run: () => show(true) }];
    if (file.group !== "drives" && file.group !== "network") return [];
    const eject = details?.eject ?? file.group === "drives";
    return [{ label: t(eject ? "desktop-icons-eject" : "home-disconnect"), enabled: !!details,
      run: () => spawn("gio", "mount", eject ? "-e" : "-u", file.uri) }];
  }
  const answer = (index: number | null) => {
    show(false);
    if (index === 1) spawn("gio", "trash", "--empty");
  };
  function dialog() {
    if (!confirm()) return;
    let handle: (key: Key) => void;
    return <layer class="relative w-full h-full items-center justify-center" place={() => ({
      output, level: "overlay", anchor: ["top", "bottom", "left", "right"],
      width: 0, height: 0, exclusiveZone: -1, keyboard: "exclusive",
    })} onKey={key => handle(key)}>
      <view class="absolute inset-0" onClick={() => answer(null)} />
      <AlertView
        alert={{
          title: t("desktop-icons-empty-trash-title"), message: t("desktop-icons-empty-trash-detail"), field: null, details: null,
          buttons: [{ label: t("home-cancel"), role: "cancel" }, { label: t("desktop-icons-empty-trash"), role: "destructive" }],
        }}
        answer={answer}
        take={handler => (handle = handler)}
        style={card}
      />
    </layer>;
  }
  return { load, entries, dialog };
}
