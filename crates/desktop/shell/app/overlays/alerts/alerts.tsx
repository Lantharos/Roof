import { createMemo, createSignal, For, scheme, tone, untrack, withScheme, type Accessor } from "@lantharos/adler";
import { toplevels, type Toplevel } from "@lantharos/adler/shell";

import { palette } from "../../../../../../app/look/palette.ts";
import { KeyChange } from "../osd/key-change.tsx";
import { alerts, type Alert } from "./feeds.ts";
import { Frozen, frozenShown } from "./frozen.tsx";
import { sheetKeys } from "./keys.ts";
import { linger, lingerEach } from "./linger.ts";
import { AlertSheet } from "./sheet.tsx";
import { StandaloneAlert } from "./standalone.tsx";
import { hexOf, toneOf, type Rgb } from "./tone.ts";

interface SheetProps {
  window: Accessor<Toplevel>;
  alert: Accessor<Alert | null>;
  frozen: Accessor<boolean>;
}

function Sheet(props: SheetProps) {
  const shownAlert = linger(props.alert);
  const shownFrozen = linger(() => props.frozen() || null);
  const frozenUp = createMemo(() => !!shownFrozen());
  const alertId = createMemo(() => shownAlert()?.value.id);
  const top = createMemo(() => shownAlert()?.value.sheet?.top ?? 0);
  const [color, setColor] = createSignal<Rgb | null>(null);
  const keys = sheetKeys();
  const sampledTone = () => {
    const sampled = color();
    return sampled ? toneOf(sampled) : scheme();
  };
  const background = () => {
    const sampled = color();
    return sampled ? hexOf(sampled) : tone(palette.bar);
  };
  const alertContent = () =>
    alertId() !== undefined && (
      <AlertSheet
        alert={untrack(shownAlert)!.value}
        background={background}
        closing={() => shownAlert()?.closing ?? true}
        take={(handler) => keys.take("alert", handler)}
      />
    );
  return (
    <sheet class="w-full h-full" toplevel={props.window().id} top={top} onKey={keys.route} onColor={setColor}>
      {withScheme(sampledTone, () => <view class="absolute inset-0">{alertContent}</view>)}
      {() =>
        frozenUp() && <Frozen window={props.window} closing={() => shownFrozen()?.closing ?? true} take={(handler) => keys.take("frozen", handler)} />
      }
    </sheet>
  );
}

function WindowSheet(props: { window: Accessor<Toplevel> }) {
  const alert = createMemo(() => (alerts() ?? []).find((alert) => alert.sheet?.window === props.window().identifier) ?? null);
  const frozen = frozenShown(props.window);
  const held = linger(() => (alert() || frozen() ? true : null));
  const up = createMemo(() => !!held());
  return <view class="absolute">{() => up() && <Sheet window={props.window} alert={alert} frozen={frozen} />}</view>;
}

export function Alerts() {
  const standalone = lingerEach(createMemo(() => (alerts() ?? []).filter((alert) => !alert.sheet)));
  return (
    <view>
      <KeyChange />
      <For each={toplevels} by={(window) => window.id}>
        {(window) => <WindowSheet window={window} />}
      </For>
      <For each={standalone} by={(held) => held.value.id}>
        {(held) => <StandaloneAlert alert={held().value} closing={() => held().closing} />}
      </For>
    </view>
  );
}
