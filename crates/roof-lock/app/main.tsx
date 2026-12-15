import { createEffect, createMemo, onScroll, outputs, quit, render } from "@lantharos/adler";

import { followScheme } from "../../../app/scheme.ts";
import { Backdrop, Covers } from "./backdrop.tsx";
import { Controls } from "./controls/controls.tsx";
import { backdrop, desktop, session } from "./feeds.ts";
import { alignment } from "./monument/look.ts";
import { Monument } from "./monument/monument.tsx";
import { createWake } from "./monument/wake.ts";
import { Notices } from "./notices.tsx";
import { followNotices, LockNotice } from "./osd.tsx";
import { conversation } from "./prompt/conversation.ts";
import { LiftedInterface, lift } from "./lift.tsx";
import { Prompt } from "./prompt/prompt.tsx";
import { Shade, shade } from "./shade.tsx";

followScheme(desktop);
followNotices();

const talk = conversation(lift);
const { progress, awake, wake, sleep, drag } = createWake({ woken: talk.start, asleep: talk.stop });
const ready = createMemo(() => !!desktop() && !!backdrop());
const look = () => desktop()!.lockLook;

createEffect(() => {
  if (session()?.unlocked) quit();
});
shade(sleep);
onScroll((delta) => (delta > 0 ? wake() : sleep()));

render(() => (
  <view class="w-full h-full relative" onClick={wake} onDrag={drag}>
    <Backdrop />
    <Covers />
    <LiftedInterface>
      <view class="absolute inset-0 starting:opacity-0 starting:scale-[1.03] delay-[196ms] ease-smooth">
        {() =>
          ready() && (
            <Monument
              look={look}
              ink={() => backdrop()!.clock}
              format={() => ({ twelveHour: desktop()!.twelveHour, seconds: desktop()!.showSeconds })}
              progress={progress}
              signIn={<Prompt conversation={talk} awake={awake} align={() => alignment(look().places.signIn)} wake={wake} sleep={sleep} unlocked={lift} />}
              side={<Notices />}
            />
          )
        }
        <Controls />
      </view>
    </LiftedInterface>
    <Shade />
    <LockNotice output={() => outputs().find((output) => output.main)?.name ?? ""} />
  </view>
));
