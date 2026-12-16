import { createEffect, createSignal, onScroll, outputs, quit, render, screen } from "@lantharos/adler";

import { followScheme } from "../../../../app/scheme.ts";
import { Backdrop, Covers } from "./backdrop.tsx";
import { Clock } from "./clocks/clock.tsx";
import { layoutFor } from "./clocks/layout.ts";
import { Controls } from "./controls/controls.tsx";
import { powerEntries } from "./controls/power.ts";
import { account, desktop, powerMenu, session } from "./feeds.ts";
import { Notices } from "./notices.tsx";
import { followNotices, LockNotice } from "./osd.tsx";
import { conversation } from "../../../../app/sign-in/conversation.ts";
import { LiftedInterface, lift } from "./lift.tsx";
import { Prompt } from "./prompt.tsx";
import { Shade, shade } from "./shade.tsx";

followScheme(desktop);
followNotices();

const [awake, setAwake] = createSignal(false);
const talk = conversation("unlock", lift);
const layout = () => layoutFor(screen().height);

const wake = () => {
  setAwake(true);
  talk.start();
};
const sleep = () => {
  setAwake(false);
  talk.stop();
};

createEffect(() => {
  if (session()?.unlocked) quit();
});
shade(sleep);
onScroll((delta) => (delta > 0 ? wake() : sleep()));

render(() => (
  <view class="w-full h-full relative" onClick={wake}>
    <Backdrop />
    <Covers />
    <LiftedInterface>
      <view class="absolute inset-0 starting:opacity-0 starting:scale-[1.03] delay-[196ms] ease-smooth">
        <Clock layout={layout} awake={awake} />
        <Prompt person={account} conversation={talk} awake={awake} bottom={() => layout().margin} wake={wake} sleep={sleep} confirmed={lift} />
        <Notices margin={() => layout().margin} />
        <Controls power={powerEntries} powerAsked={powerMenu} />
      </view>
    </LiftedInterface>
    <Shade />
    <LockNotice output={() => outputs().find((output) => output.main)?.name ?? ""} />
  </view>
));
