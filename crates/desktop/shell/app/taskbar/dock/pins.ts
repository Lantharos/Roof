import { apps, post } from "@lantharos/adler/shell";
import { desktop } from "../../feeds.ts";
import { allowed } from "../../start/search/access.ts";
import { launcher } from "../../start/pins/layout.ts";
import { closeStart } from "../../start/state.ts";
import { bare } from "./groups.ts";

export function pinDrop(uris: string[], target?: string, after = false): boolean {
  const prefs = desktop();
  if (!prefs?.taskbar.showPinned || uris.length !== 1 || !uris[0]!.endsWith(".desktop")) return false;
  const found = apps().find(entry => entry.launchable && entry.file === uris[0]);
  if (!found || !allowed(found.id)) return false;
  const key = bare(found.id);
  if (key !== target) {
    const favorites = prefs.pinned.filter(id => bare(id) !== key);
    const at = favorites.findIndex(id => bare(id) === target);
    favorites.splice(at < 0 ? favorites.length : at + Number(after), 0, launcher(found.id));
    post("start", { favorites });
  }
  closeStart();
  return true;
}
