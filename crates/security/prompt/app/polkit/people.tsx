import { symbol, tw, type Accessor } from "@lantharos/adler";

import { t } from "../../../../../app/i18n/index.ts";
import { palette } from "../../../../../app/look/palette.ts";
import type { Administrator } from "../feeds.ts";

const MANY = 3;
const person = tw("flex items-center gap-2 py-1 pl-1 pr-3 rounded-full bg-fill-8 hover:bg-fill-14");
const chosenPerson = tw("flex items-center gap-2 py-1 pl-1 pr-3 rounded-full bg-checked");
const only = tw("flex items-center gap-2");
const column = tw("flex-col gap-1.5");
const row = tw("flex gap-1.5");

export const nameOf = (administrator: Administrator) => administrator.name ?? t("polkit-administrator");

function Avatar(props: { administrator: Administrator }) {
  const { icon } = props.administrator;
  return icon ? (
    <image class="size-[22px] rounded-full" src={icon} fit="cover" />
  ) : (
    <view class="size-[22px] items-center justify-center rounded-full bg-fill-12">
      <image class="size-[14px]" src={symbol("avatar-default")} fit="contain" tint={palette["ink-94"]} />
    </view>
  );
}

/** The administrators who may allow the change, as chips to pick from when there's more than one. */
export function People(props: { people: Administrator[]; chosen: Accessor<number>; choose: (uid: number) => void }) {
  const many = props.people.length > MANY;
  const choice = props.people.length > 1;
  const style = (uid: number) => () => (!choice ? only : uid === props.chosen() ? chosenPerson : person);
  return (
    <view style={many ? column : row}>
      {props.people.map((administrator) => (
        <view style={style(administrator.uid)} onClick={() => choice && props.choose(administrator.uid)}>
          <Avatar administrator={administrator} />
          <view class="text-[13px] font-medium text-ink">{nameOf(administrator)}</view>
        </view>
      ))}
    </view>
  );
}
