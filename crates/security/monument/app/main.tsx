import { createEffect, createMemo, onScroll, outputs, quit, render } from "@lantharos/adler";

import { followScheme } from "../../../../app/scheme.ts";
import { Backdrop, Covers } from "./backdrop.tsx";
import { Controls } from "./controls/controls.tsx";
import { powerEntries } from "./controls/power.ts";
import { account, backdrop, desktop, powerMenu, session } from "./feeds.ts";
import { alignment } from "./faces/look.ts";
import { Monument } from "./faces/monument.tsx";
import { createWake } from "./faces/wake.ts";
import { Notices } from "./notices.tsx";
import { followNotices, LockNotice } from "./osd.tsx";
import { conversation } from "../../../../app/sign-in/conversation.ts";
import { LiftedInterface, lift } from "./lift.tsx";
import { Prompt } from "./prompt.tsx";
import { Shade, shade } from "./shade.tsx";

followScheme(desktop);
followNotices();

const talk = conversation("unlock", lift);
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
              signIn={<Prompt person={account} conversation={talk} awake={awake} align={() => alignment(look().places.signIn)} wake={wake} sleep={sleep} confirmed={lift} />}
              side={<Notices />}
            />
          )
        }
        <Controls power={powerEntries} powerAsked={powerMenu} />
      </view>
    </LiftedInterface>
    <Shade />
    <LockNotice output={() => outputs().find((output) => output.main)?.name ?? ""} />
  </view>
));
