import { symbol, tw, type Accessor, type Style } from "@lantharos/adler";

import { accent } from "../../../../../app/look/accent.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/look/palette.ts";
import type { Person } from "./feeds.ts";

const row = tw("h-11 flex items-center gap-3 pl-1.5 pr-4 rounded-full hover:bg-fill-10");
const chosenRow: Style = { ...tw("h-11 flex items-center gap-3 pl-1.5 pr-4 rounded-full"), background: accent.checked };

function Face(props: { icon: string | null }) {
  return props.icon ? (
    <image class="size-8 rounded-full" src={props.icon} fit="cover" />
  ) : (
    <view class="size-8 items-center justify-center rounded-full bg-fill-12">
      <image class="size-[18px]" src={symbol("avatar-default")} fit="contain" tint={palette["ink-94"]} />
    </view>
  );
}

export interface PeopleProps {
  people: Accessor<Person[]>;
  others: Accessor<boolean>;
  chosen: Accessor<Person | null | undefined>;
  choose: (person: Person | null) => void;
  bottom: number;
}

export function People(props: PeopleProps) {
  const rows = () => [...props.people(), ...(props.others() ? [null] : [])];
  return () =>
    rows().length > 1 && (
      <view class="absolute flex-col items-stretch gap-1" style={{ inset: [null, 34, props.bottom, null] }}>
        {rows().map((person) => (
          <view style={() => (props.chosen() === person ? chosenRow : row)} onClick={() => props.choose(person)}>
            <Face icon={person?.icon ?? null} />
            <view class="text-sm font-medium text-ink">{person?.name ?? t("greeter-another-account")}</view>
          </view>
        ))}
      </view>
    );
}
