import { after, batch, createSignal, type Accessor } from "@lantharos/adler";

const CLOSE_MS = 167;

export interface Panel {
  shown: Accessor<boolean>;
  leaving: Accessor<boolean>;
  open(): void;
  close(): void;
  toggle(): void;
  dismissed(): void;
  pointing(inside: boolean): void;
}

export const opened = (panel: Panel) => panel.shown() && !panel.leaving();

export function createPanel(prepare: () => void = () => {}): Panel {
  const [shown, setShown] = createSignal(false);
  const [leaving, setLeaving] = createSignal(false);
  let finishClosing = () => {};
  let pointerOnToggle = false;
  let closedByToggle = false;

  const open = () => {
    finishClosing();
    finishClosing = () => {};
    batch(() => {
      if (leaving()) {
        setShown(false);
        setLeaving(false);
      }
      if (!shown()) prepare();
      setShown(true);
    });
  };

  const close = () => {
    if (!shown() || leaving()) return;
    setLeaving(true);
    finishClosing = after(CLOSE_MS, () => {
      finishClosing = () => {};
      batch(() => {
        setShown(false);
        setLeaving(false);
      });
    });
  };

  return {
    shown,
    leaving,
    open,
    close,
    toggle() {
      if (closedByToggle) {
        closedByToggle = false;
        return;
      }
      if (shown() && !leaving()) close();
      else open();
    },
    dismissed() {
      closedByToggle = pointerOnToggle && shown() && !leaving();
      close();
    },
    pointing(inside) {
      pointerOnToggle = inside;
      if (!inside) closedByToggle = false;
    },
  };
}
