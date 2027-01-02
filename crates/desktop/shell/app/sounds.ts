import { after, createEffect } from "@lantharos/adler";
import { feed, post } from "@lantharos/adler/shell";

import { laidOut } from "../../../../app/session/startup.ts";
import { signedIn } from "./overlays/session/arrival.tsx";
import { battery } from "./feeds.ts";
import { bluez } from "./panels/quick/state.ts";

const SETTLE_MS = 300;
const DISCHARGING = 2;
const PLUGGED_IN = [1, 4, 5];

const plugged = feed<string[]>("plugged");
const chime = (name: string) => post("chime", { name });

let settled = () => {};

function settle(name: string) {
  settled();
  settled = after(SETTLE_MS, () => chime(name));
}

function followDevices(listed: () => string[] | undefined) {
  let known: string[] | undefined;
  createEffect(() => {
    const now = listed();
    const before = known;
    known = now;
    if (!now || !before) return;
    if (now.some((device) => !before.includes(device))) settle("device-added");
    else if (before.some((device) => !now.includes(device))) settle("device-removed");
  });
}

function followCharger() {
  let discharging = false;
  createEffect(() => {
    const state = battery()?.state ?? 0;
    if (state === DISCHARGING) discharging = true;
    if (!discharging || !PLUGGED_IN.includes(state)) return;
    discharging = false;
    chime("power-plug");
  });
}

export function followSounds() {
  createEffect(() => {
    if (signedIn() && laidOut()) chime("desktop-login");
  });
  followCharger();
  followDevices(plugged);
  followDevices(() => bluez()?.devices?.filter((device) => device.connected).map((device) => device.path));
}
