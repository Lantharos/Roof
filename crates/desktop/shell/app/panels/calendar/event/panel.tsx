import { For, onCleanup, tw, untrack, type Child, type Key } from "@lantharos/adler";

import { suppliedPanel } from "../../frame/panel.ts";
import { besidePanel, type PanelPlace } from "../../frame/placement.ts";
import { Details } from "./details.tsx";
import type { Draft } from "./draft.ts";
import { Form } from "./form.tsx";
import { closeEvent, shown } from "./state.ts";

const frame = tw("w-[320px] flex-col gap-2.5 p-5 rounded-3xl glass bg-glass border border-ink/10");

export function EventPanel(props: { place: PanelPlace }) {
  const panel = suppliedPanel(shown);
  onCleanup(closeEvent);
  let keys: ((key: Key) => void) | undefined;
  const contents = (draft: Draft): Child => {
    keys = undefined;
    if (draft.access === "none") return <Details draft={draft} />;
    return <Form draft={draft} keys={(listener) => (keys = listener)} />;
  };
  return (
    <For each={panel.items} by={() => "event"}>
      {(draft) => (
        <popup
          {...besidePanel(props.place)}
          fluidShape="sheet"
          fluid={panel.open}
          onClose={closeEvent}
          onKey={(key) => (key.key === "Escape" ? closeEvent() : keys?.(key))}
        >
          <view style={frame}>{() => { const current = draft(); return untrack(() => contents(current)); }}</view>
        </popup>
      )}
    </For>
  );
}
