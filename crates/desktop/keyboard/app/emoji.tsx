import { createMemo, createSignal, tw } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";

import { t } from "../../../../app/i18n/index.ts";
import { emoji, type EmojiEntry } from "./feeds.ts";
import { GAP, keysHeight, keysWidth } from "./geometry.ts";
import { type } from "./typing.ts";

const SECTIONS = [
  { group: "smileys", label: "🙂️" },
  { group: "people", label: "👍️" },
  { group: "nature", label: "🌷️" },
  { group: "food", label: "🍴️" },
  { group: "travel", label: "✈️" },
  { group: "activities", label: "🏃️" },
  { group: "objects", label: "🔔️" },
  { group: "symbols", label: "❤️" },
  { group: "flags", label: "🚩️" },
];
const ROWS = 4;
const SWIPE = 300;

const cell = tw("items-center justify-center rounded-xl active:bg-button-pressed text-[26px] font-emoji text-ink");
const tab = tw("items-center justify-center rounded-xl active:bg-button-pressed text-[19px] font-emoji text-ink");
const openTab = tw("items-center justify-center rounded-xl bg-checked text-[19px] font-emoji text-ink");
const letters = tw("items-center justify-center rounded-xl bg-action active:bg-action-pressed text-[15px] font-semibold text-ink");

let requested = false;

function label(entry: EmojiEntry): string {
  return typeof entry === "string" ? entry : entry[0];
}

export function Emoji(props: { close: () => void }) {
  if (!requested) {
    requested = true;
    post("emoji", null);
  }
  const [section, setSection] = createSignal(0);
  const [page, setPage] = createSignal(0);
  const size = () => keysHeight() / (ROWS + 1);
  const perRow = () => Math.max(1, Math.floor(keysWidth() / size()));
  const perPage = () => perRow() * ROWS;
  const entries = createMemo(() => emoji()?.find((group) => group.group === SECTIONS[section()].group)?.emoji ?? []);
  const pages = () => Math.max(1, Math.ceil(entries().length / perPage()));
  const visible = () => entries().slice(page() * perPage(), (page() + 1) * perPage());

  const open = (index: number, at: "start" | "end") => {
    setSection((index + SECTIONS.length) % SECTIONS.length);
    setPage(at === "start" ? 0 : pages() - 1);
  };
  const turn = (step: number) => {
    const next = page() + step;
    if (next < 0) open(section() - 1, "end");
    else if (next >= pages()) open(section() + 1, "start");
    else setPage(next);
  };
  const box = () => ({ width: size() - GAP, height: size() - GAP, margin: [GAP / 2, GAP / 2, GAP / 2, GAP / 2] as [number, number, number, number] });

  return (
    <view class="flex-col grow items-center">
      <view
        class="flex-row grow"
        style={() => ({ wrap: true, width: perRow() * size(), align: "start" })}
        onDrag={{ end: (velocity) => Math.abs(velocity) > SWIPE && turn(velocity < 0 ? 1 : -1) }}
      >
        {() => visible().map((entry) => <view style={() => ({ ...cell, ...box() })} onClick={() => type(label(entry))}>{label(entry)}</view>)}
      </view>
      <view class="flex-row">
        <view style={() => ({ ...letters, ...box(), width: size() * 1.5 - GAP })} onClick={props.close}>
          {t("osk-letters-key")}
        </view>
        {SECTIONS.map((entry, index) => (
          <view style={() => ({ ...(section() === index ? openTab : tab), ...box() })} onClick={() => open(index, "start")}>
            {entry.label}
          </view>
        ))}
      </view>
    </view>
  );
}
