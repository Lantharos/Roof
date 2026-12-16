import { center } from "../center/center.tsx";
import { quick } from "../quick/quick.tsx";
import { closeStart } from "../start/state.ts";

export function closePanels() {
  closeStart();
  center.close();
  quick.close();
}
