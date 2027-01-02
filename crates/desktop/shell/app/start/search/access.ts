import { feed } from "@lantharos/adler/shell";
export const access = feed<{ home: string; apps: string[] | null; hidden: string[] | null }>("search-access");
export const unrestricted = () => access()?.apps === null;
export function allowed(id: string) {
  const policy = access();
  return !!policy && (!policy.apps || policy.apps.includes(id.replace(/\.desktop$/, "")));
}
export function shownPage(id: string) {
  const hidden = access()?.hidden;
  return allowed("com.lantharos.settings") && !hidden?.includes(id) && !hidden?.includes(id.split("/")[0]!) &&
    (unrestricted() || ["network", "network/wifi", "sound", "sound/custom"].includes(id));
}
