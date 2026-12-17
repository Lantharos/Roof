import { after, type Child, createSignal, quit, revealSession, screen, type Style } from "@lantharos/adler";

import { desktop } from "./feeds.ts";

const LIFT_MS = 560;
const UI_SHARE = 0.4;

const [lifting, setLifting] = createSignal(false);

export function lift() {
  if (lifting()) return;
  revealSession();
  setLifting(true);
  after(LIFT_MS, quit);
}

function Lifted(props: { scale: number; duration: number; children: Child }) {
  const sliding = () => {
    const look = desktop()?.lockLook;
    return look?.transition === "slide" && look.material !== "clear";
  };
  const style = (): Style => ({
    position: "absolute",
    inset: [0, 0, 0, 0],
    opacity: lifting() && !sliding() ? 0 : 1,
    scale: lifting() && !sliding() ? props.scale : 1,
    y: lifting() && sliding() ? -screen().height : 0,
    settle: "smooth",
    settleDuration: sliding() ? LIFT_MS : props.duration,
  });
  return <view style={style}>{props.children}</view>;
}

export function LiftedFrost(props: { children: Child }) {
  return (
    <Lifted scale={1.04} duration={LIFT_MS}>
      {props.children}
    </Lifted>
  );
}

export function LiftedInterface(props: { children: Child }) {
  return (
    <Lifted scale={1.03} duration={LIFT_MS * UI_SHARE}>
      {props.children}
    </Lifted>
  );
}
