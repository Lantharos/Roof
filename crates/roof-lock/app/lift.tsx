import { after, type Child, createSignal, quit, revealSession, type Style } from "@lantharos/adler";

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
  const style = (): Style => ({
    position: "absolute",
    inset: [0, 0, 0, 0],
    opacity: lifting() ? 0 : 1,
    scale: lifting() ? props.scale : 1,
    settle: "smooth",
    settleDuration: props.duration,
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
