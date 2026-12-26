import type { Accessor, Child } from "@lantharos/adler";

import { palette } from "../../../../../app/look/palette.ts";
import { Method, type MethodProps } from "../../../../../app/sign-in/method.tsx";
import type { Entry } from "./prompt.tsx";

const WAITING_ICON = 36;

interface MethodEntryProps extends Pick<MethodProps, "conversation" | "ways" | "way" | "reading" | "use"> {
  entry: Entry;
  custom?: Accessor<Child>;
}

/** The ways to sign in, as wide as the recovery key's words. */
export function MethodEntry({ entry, ...method }: MethodEntryProps) {
  return (
    <view class="w-[360px]">
      <Method
        {...method}
        text={entry.text}
        revealed={entry.revealed}
        offset={entry.offset}
        focus={entry.focus}
        reveal={entry.reveal}
        submit={entry.submit}
        warning={palette.ink}
        waitingIcon={WAITING_ICON}
      />
    </view>
  );
}
