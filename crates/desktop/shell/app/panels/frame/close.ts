import { center } from "../center.tsx";
import { privacy } from "../privacy/privacy.tsx";
import { quick } from "../quick/quick.tsx";
import { closeStart } from "../../start/state.ts";

export function closePanels() {
  closeStart();
  center.close();
  quick.close();
  privacy.close();
}
