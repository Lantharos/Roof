import { after, type Child, createSignal, quit, screen } from "@lantharos/adler";
import { displaysOn, revealSession } from "@lantharos/adler/shell";

import { Frost, Lifted, liftTime } from "../../../../app/look/frost.tsx";
import { desktop } from "./feeds.ts";

const UI_SHARE = 0.4;

const [lifting, setLifting] = createSignal(false);
const look = () => desktop()?.lockLook;
const height = () => screen().height;

export function lift() {
  if (lifting()) return;
  revealSession();
  setLifting(true);
  after(liftTime(look()), quit);
}

export function LiftedFrost() {
  return (
    <Lifted lifting={lifting} look={look} height={height} scale={1.04}>
      <Frost still={() => !displaysOn()} />
    </Lifted>
  );
}

export function LiftedInterface(props: { children: Child }) {
  return (
    <Lifted lifting={lifting} look={look} height={height} scale={1.03} share={UI_SHARE}>
      {props.children}
    </Lifted>
  );
}
