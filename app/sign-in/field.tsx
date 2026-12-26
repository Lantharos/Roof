import { createMemo, symbol, tw, type Accessor, type Style } from "@lantharos/adler";
import { Caret, textCursor } from "../controls/text-input.tsx";

import { accent } from "../look/accent.ts";
import { palette } from "../look/palette.ts";

const tool = tw("size-8 shrink-0 mr-0.5 items-center justify-center rounded-full hover:bg-fill-12 active:bg-fill-16");
const go = tw("size-8 shrink-0 mr-1.5 items-center justify-center rounded-full bg-fill-16 hover:bg-fill-24 active:bg-fill-24 starting:opacity-0 starting:scale-70");

export interface FieldProps {
  text: Accessor<string>;
  hint: Accessor<string>;
  secret: Accessor<boolean>;
  revealed: Accessor<boolean>;
  waiting: Accessor<boolean>;
  offset: Accessor<number>;
  wide?: boolean;
  focused?: Accessor<boolean>;
  focus?: () => void;
  reveal: () => void;
  submit: () => void;
}

export function Field(props: FieldProps) {
  const typed = createMemo(() => props.text() !== "");
  const focused = () => props.focused?.() ?? true;
  const shown = () => (props.secret() && !props.revealed() ? "•".repeat([...props.text()].length) : props.text());
  const style = (): Style => ({
    ...(props.wide ? { grow: 1 } : { width: 300 }),
    height: 44,
    radius: 999,
    direction: "row",
    align: "center",
    background: palette["fill-20"],
    borderWidth: 2,
    borderColor: focused() ? accent.focus : "#00000000",
    opacity: props.waiting() ? 0.55 : 1,
    x: props.offset(),
    settle: "snappy",
  });
  return (
    <view style={style} onClick={props.focus}>
      <view class="grow h-full flex items-center pl-[18px] pr-2 overflow-hidden" onHover={textCursor()} onClick={props.focus}>
        {() => typed() && <view class="text-[15px] font-medium text-ink truncate">{shown}</view>}
        {() => focused() && !props.waiting() && <Caret watch={props.text} height={18} />}
        {() => !typed() && <view class="pl-px text-[15px] font-medium text-ink-55 truncate">{props.hint}</view>}
      </view>
      {() =>
        props.secret() && (
          <view style={tool} onClick={props.reveal}>
            <image class="size-4" src={() => symbol(props.revealed() ? "view-conceal" : "view-reveal")} fit="contain" tint={palette["ink-80"]} />
          </view>
        )
      }
      {() =>
        typed() && focused() && (
          <view style={go} onClick={props.submit}>
            <image class="size-4" src={symbol("go-next")} fit="contain" tint={palette["ink-80"]} />
          </view>
        )
      }
    </view>
  );
}
