import { createEffect, createSignal, tw, type Key } from "@lantharos/adler";
import { feed, type LayerPlace } from "@lantharos/adler/shell";

import { t } from "../../../../../../app/i18n/index.ts";
import { locked } from "../../feeds.ts";
import { Glyph } from "../../glyph.tsx";
import { writeSetting } from "../../panels/quick/state.ts";
import { AlertView } from "../alerts/view.tsx";

const PLACE: LayerPlace = { level: "overlay", anchor: ["top", "right", "bottom", "left"], width: 0, height: 0, exclusiveZone: -1, keyboard: "exclusive" };
const card = tw("w-[420px] flex-col gap-6 p-6 rounded-[28px] glass bg-glass-deep starting:scale-80 starting:opacity-0 ease-arrive");

interface Change {
  feature: "sticky" | "slow";
  enabled: boolean;
}

const toggled = feed<Change>("keyboard-access");

export function KeyChange() {
  const [shown, show] = createSignal<Change | null>(null);
  createEffect(() => {
    const change = toggled();
    if (change) show(change);
  });
  return () => {
    const change = shown();
    if (!change || locked()) return null;
    const { feature, enabled } = change;
    const sticky = feature === "sticky";
    const title = sticky
      ? t(enabled ? "kbd-a11y-sticky-keys-on" : "kbd-a11y-sticky-keys-off")
      : t(enabled ? "kbd-a11y-slow-keys-on" : "kbd-a11y-slow-keys-off");
    const message = sticky
      ? t(enabled ? "kbd-a11y-sticky-keys-on-description" : "kbd-a11y-sticky-keys-off-description")
      : t("kbd-a11y-slow-keys-description");
    const answer = (index: number | null) => {
      if (index === 0) writeSetting(`/org/gnome/desktop/a11y/keyboard/${feature}keys-enable`, String(!enabled));
      show(null);
    };
    let handle: (key: Key) => void;
    return (
      <layer class="w-full h-full items-center justify-center bg-lightbox starting:opacity-0" place={PLACE} onKey={(key) => handle(key)}>
        <AlertView
          alert={{
            title, message, field: null, details: null,
            buttons: [
              { label: t(enabled ? "kbd-a11y-turn-off" : "kbd-a11y-turn-on"), role: "cancel" },
              { label: t(enabled ? "kbd-a11y-leave-on" : "kbd-a11y-leave-off"), role: "default" },
            ],
          }}
          answer={answer}
          take={(handler) => (handle = handler)}
          header={<Glyph name="input-keyboard" />}
          style={card}
        />
      </layer>
    );
  };
}
