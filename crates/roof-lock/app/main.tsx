import { createEffect, createSignal, onScroll, quit, render, screen } from "@lantharos/adler";

import { followScheme } from "../../../app/scheme.ts";
import { Backdrop } from "./backdrop.tsx";
import { Clock } from "./clock.tsx";
import { Controls } from "./controls/controls.tsx";
import { desktop, session } from "./feeds.ts";
import { layoutFor } from "./layout.ts";
import { conversation } from "./prompt/conversation.ts";
import { Prompt } from "./prompt/prompt.tsx";

followScheme(desktop);

const [awake, setAwake] = createSignal(false);
const talk = conversation(quit);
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
onScroll((delta) => (delta > 0 ? wake() : sleep()));

render(() => (
  <view class="w-full h-full relative" onClick={wake}>
    <Backdrop />
    <view class="absolute inset-0 starting:opacity-0 starting:scale-[1.03] delay-[196ms] ease-smooth">
      <Clock layout={layout} awake={awake} />
      <Prompt conversation={talk} awake={awake} bottom={() => layout().margin} wake={wake} sleep={sleep} />
      <Controls />
    </view>
  </view>
));
