import { privacy } from "../privacy/privacy.tsx";
import { statusPanel } from "./status.ts";
import { closeStart } from "../../start/state.ts";

export function closePanels() {
  closeStart();
  statusPanel.close();
  privacy.close();
}
