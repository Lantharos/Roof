import { after, createEffect, createMemo, quit, render, tw } from "@lantharos/adler";
import { post, displaysOn, outputs } from "@lantharos/adler/shell";

import { followScheme } from "../../../../app/look/scheme.ts";
import { Backdrop, clockInk, Covers } from "./backdrop.tsx";
import { Controls } from "./controls/controls.tsx";
import { powerEntries } from "./controls/power.ts";
import { account, desktop, powerMenu, session } from "./feeds.ts";
import { alignment } from "./faces/look.ts";
import { Monument } from "./faces/monument.tsx";
import { createWake } from "./faces/wake.ts";
import { Widgets } from "./widgets.tsx";
import { Notices } from "./notices.tsx";
import { followNotices, LockNotice } from "./osd.tsx";
import { fingerprint, reading } from "../../../../app/sign-in/fingerprint.ts";
import { LiftedInterface, lift } from "./lift.tsx";
import { MethodEntry } from "./prompt/entry.tsx";
import { signInPanel, SignInKeyboard } from "./prompt/panel.tsx";
import { Prompt, type Entry } from "./prompt/prompt.tsx";
import { unlocking } from "./prompt/unlocking.ts";
import { Shade, shade } from "./shade.tsx";

followScheme(desktop);
followNotices();

let editing = false;
const sign = unlocking(() => {
  if (editing) post("edit-after-unlock", true);
  lift();
});
const { talk } = sign;
const { progress, awake, wake, sleep, drag } = createWake({ woken: sign.resume, asleep: () => {
  editing = false;
  sign.stop();
} });
let cancel = () => {};
let held = false;
const pull = {
  start(x: number, y: number, width: number, height: number) {
    held = false;
    drag.start!(x, y, width, height);
    if (!awake()) cancel = after(500, () => {
      held = editing = true;
      wake();
    });
  },
  move(x: number, y: number) {
    if (Math.hypot(x, y) > 8) cancel();
    if (!held) drag.move!(x, y);
  },
  end(x: number, y: number) {
    cancel();
    if (!held) drag.end!(x, y);
  },
};
const ready = createMemo(() => !!desktop());
const look = () => desktop()!.lockLook;

createEffect(() => {
  if (session()?.unlocked) quit();
});
shade(sleep, awake);
const panel = signInPanel(() => awake() && !talk.waiting() && sign.way() !== "fingerprint");

function SignInEntry(entry: Entry) {
  fingerprint(sign.scanned, entry.shake);
  return <MethodEntry entry={entry} conversation={talk} ways={sign.usable} way={sign.way} reading={reading} use={sign.use} />;
}

render(() => (
  <view class="w-full h-full relative">
    <Backdrop />
    <Covers />
    <LiftedInterface>
      <view
        style={() => ({ ...panel.space(), ...(displaysOn() ? tw("starting:opacity-0 starting:scale-[1.03] delay-[196ms] ease-smooth") : {}) })}
        onClick={() => { if (!held) wake(); }}
        onDrag={pull}
        onScroll={(delta) => delta && (delta > 0 ? wake() : sleep())}
      >
        {() =>
          ready() && (
            <Monument
              look={look}
              ink={clockInk}
              format={() => ({ twelveHour: desktop()!.twelveHour, seconds: desktop()!.showSeconds })}
              progress={progress}
              reserved={panel.reserved}
              signIn={<Prompt panel={panel} person={account} conversation={talk} awake={awake} align={() => alignment(look().places.signIn)} wake={wake} sleep={sleep} entry={SignInEntry} subject={sign.way} typing={sign.typing} />}
              side={<Notices />}
              widgets={() => look().widgets.length > 0 && !awake() && <Widgets items={() => look().widgets} />}
            />
          )
        }
        <Controls power={powerEntries} powerAsked={powerMenu} />
      </view>
      <SignInKeyboard panel={panel} />
    </LiftedInterface>
    <Shade />
    <LockNotice output={() => outputs().find((output) => output.main)?.name ?? ""} />
  </view>
));
