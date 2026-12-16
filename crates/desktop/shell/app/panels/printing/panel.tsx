import { t } from "../../../../../../app/i18n/index.ts";
import { after, createEffect, createMemo, createSignal, tw, untrack, type Color } from "@lantharos/adler";

import { palette } from "../../../../../../app/palette.ts";
import { center } from "../center.tsx";
import { quick } from "../quick/quick.tsx";
import { Glyph } from "../../glyph.tsx";
import { startShown } from "../../start/state.ts";
import { InkBar, ProgressBar } from "./bars.tsx";
import { cancel, dismiss, printerName, titleOf, view, type Job, type Look, type Marker, type View } from "./state.ts";

const LEAVE_MS = 250;
const SOME_LEFT = -3;
const shown = tw("w-[380px] flex-col gap-3 p-3.5 rounded-3xl glass bg-glass border border-ink/10 ease-arrive starting:opacity-0 starting:translate-y-12");
const leaving = tw("w-[380px] flex-col gap-3 p-3.5 rounded-3xl glass bg-glass border border-ink/10 opacity-0 translate-y-12");
const iconButton = tw("size-8 flex items-center justify-center rounded-lg hover:bg-fill-15 active:squeeze");
const textButton = tw("px-3.5 py-[7px] rounded-full bg-fill-10 hover:bg-fill-16 active:bg-checked active:squeeze");

const BADGES: Record<Look, [string, Color]> = {
  printing: ["printer", palette.ink],
  done: ["object-select", palette.success],
  failed: ["dialog-error", palette.danger],
};

function Header(props: { view: () => View }) {
  return (
    <view class="flex items-center gap-3">
      <view class="size-9 shrink-0 flex items-center justify-center rounded-xl bg-fill-7">
        {() => {
          const [name, tint] = BADGES[props.view().look];
          return <Glyph name={name} tint={tint} />;
        }}
      </view>
      <view class="grow w-0 flex-col gap-0.5">
        <view class="text-sm font-semibold text-ink truncate">{() => props.view().title}</view>
        <view class="text-xs text-ink-62 truncate">{() => props.view().subtitle}</view>
      </view>
      <view style={iconButton} onClick={dismiss}>
        <Glyph name="window-close" />
      </view>
    </view>
  );
}

function Progress(props: { view: () => View }) {
  return (
    <view class="flex-col gap-3">
      <ProgressBar progress={() => props.view().progress} />
      <view class="flex items-center gap-3">
        <view class="grow text-xs text-ink-62 tabular-nums">{() => props.view().caption}</view>
        <view style={textButton} onClick={() => props.view().current && cancel(props.view().current!)}>
          <view class="text-[13px] font-medium text-ink">{t("printing-cancel")}</view>
        </view>
      </view>
    </view>
  );
}

function Warnings(props: { list: [string, boolean][] }) {
  return (
    <view class="flex-col gap-1.5">
      {props.list.map(([text, serious]) => {
        const tint = serious ? palette.danger : palette.warning;
        return (
          <view class="flex gap-2 px-3 py-2.5 rounded-xl bg-fill-7">
            <Glyph name="dialog-warning" tint={tint} />
            <view class="grow w-0 text-[13px] font-medium" style={{ color: tint }}>
              {text}
            </view>
          </view>
        );
      })}
    </view>
  );
}

function Queue(props: { jobs: Pick<Job, "id" | "printer" | "name">[] }) {
  return (
    <view class="flex-col gap-0.5">
      {props.jobs.map((job) => (
        <view class="flex items-center gap-2 py-1.5 pr-1 pl-3 rounded-xl bg-fill-7">
          <view class="grow w-0 flex-col">
            <view class="text-[13px] font-semibold text-ink truncate">{titleOf(job)}</view>
            <view class="text-[11px] text-ink-65 truncate">{printerName(job.printer)}</view>
          </view>
          <view style={iconButton} onClick={() => cancel(job)}>
            <Glyph name="window-close" />
          </view>
        </view>
      ))}
    </view>
  );
}

function inkLevel(marker: Marker) {
  if (marker.level >= 0) return `${marker.level}%`;
  return marker.level === SOME_LEFT ? t("printing-ink-some") : t("printing-ink-unknown");
}

function Ink(props: { markers: Marker[] }) {
  return (
    <view class="flex-col gap-2.5 px-0.5">
      {props.markers.map((marker) => (
        <view class="flex-col gap-1.5">
          <view class="flex items-center">
            <view class="grow w-0 text-xs font-medium text-ink truncate">{marker.name}</view>
            <view class="text-xs text-ink-62 tabular-nums">{inkLevel(marker)}</view>
          </view>
          <InkBar level={marker.level} colors={marker.colors} />
        </view>
      ))}
    </view>
  );
}

function warningsOf(view: View): [string, boolean][] {
  return [...view.problems.map(({ text, serious }): [string, boolean] => [text, serious]), ...view.notes.map((note): [string, boolean] => [note, true])];
}

function Card(props: { view: () => View; leaving: () => boolean }) {
  const warnings = createMemo(() => JSON.stringify(warningsOf(props.view())));
  const queue = createMemo(() => JSON.stringify(props.view().queue.map(({ id, printer, name }) => ({ id, printer, name }))));
  const markers = createMemo(() => JSON.stringify(props.view().markers));
  return (
    <view style={() => (props.leaving() ? leaving : shown)}>
      <Header view={props.view} />
      {() => props.view().look === "printing" && <Progress view={props.view} />}
      {() => warnings() !== "[]" && <Warnings list={JSON.parse(warnings())} />}
      {() => queue() !== "[]" && <Queue jobs={JSON.parse(queue())} />}
      {() => markers() !== "[]" && <Ink markers={JSON.parse(markers())} />}
    </view>
  );
}

export function PrintPanel() {
  const allowed = () => !quick.shown() && !center.shown() && !startShown();
  const wanted = () => view() !== null && allowed();
  const [last, setLast] = createSignal<View | null>(null);
  const [leaving, setLeaving] = createSignal(false);
  let finish = () => {};
  createEffect(() => {
    const current = view();
    if (current) setLast(current);
  });
  createEffect(() => {
    finish();
    if (wanted()) return setLeaving(false);
    if (!untrack(last)) return;
    setLeaving(true);
    finish = after(LEAVE_MS, () => setLast(null));
  });
  const opened = createMemo(() => last() !== null);
  return () =>
    opened() && (
      <popup side="top" align="end" grab={false} class="pb-3">
        <Card view={() => last()!} leaving={leaving} />
      </popup>
    );
}
