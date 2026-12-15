import { desktop } from "../../../feeds.ts";
import { awake, keepAwake } from "../../../quick/pages/power.tsx";
import { act, bluez, wifi, writeSetting } from "../../../quick/state.ts";
import { runSession, SESSION_ACTIONS } from "../../launch.ts";
import { recordLaunch } from "../history.ts";
import { symbolIcon } from "../icons.ts";
import type { Ranked, SearchItem } from "../item.ts";
import { rank, searchable, type Query, type Searchable } from "../ranking.ts";

const LIMIT = 3;
const BIAS = 0.2;

interface Toggle {
  key: string;
  icon: string;
  turnOn: string;
  turnOff: string;
  keywords: string;
  shown: () => boolean;
  on: () => boolean;
  flip: () => void;
}

const TOGGLES: Toggle[] = [
  {
    key: "dark-style",
    icon: "dark-mode",
    turnOn: "Switch to dark style",
    turnOff: "Switch to light style",
    keywords: "dark style, dark mode, dark theme, light style, light mode, light theme",
    shown: () => true,
    on: () => desktop()?.dark ?? false,
    flip: () => writeSetting("/org/gnome/desktop/interface/color-scheme", desktop()?.dark ? "'default'" : "'prefer-dark'"),
  },
  {
    key: "do-not-disturb",
    icon: "notifications-disabled",
    turnOn: "Turn on Do Not Disturb",
    turnOff: "Turn off Do Not Disturb",
    keywords: "do not disturb, dnd, focus, quiet, silence notifications, mute notifications",
    shown: () => true,
    on: () => desktop()?.showBanners === false,
    flip: () => writeSetting("/org/gnome/desktop/notifications/show-banners", desktop()?.showBanners === false ? "true" : "false"),
  },
  {
    key: "wifi",
    icon: "network-wireless",
    turnOn: "Turn on Wi-Fi",
    turnOff: "Turn off Wi-Fi",
    keywords: "wifi, wi-fi, wireless, wlan",
    shown: () => wifi()?.available ?? false,
    on: () => wifi()?.enabled ?? false,
    flip: () => act("wifi", { on: !wifi()?.enabled }),
  },
  {
    key: "bluetooth",
    icon: "bluetooth-active",
    turnOn: "Turn on Bluetooth",
    turnOff: "Turn off Bluetooth",
    keywords: "bluetooth",
    shown: () => bluez()?.available ?? false,
    on: () => bluez()?.powered ?? false,
    flip: () => act("bluetooth", { on: !bluez()?.powered }),
  },
  {
    key: "keep-awake",
    icon: "view-reveal",
    turnOn: "Keep awake",
    turnOff: "Stop keeping awake",
    keywords: "keep awake, stay awake, caffeine, prevent sleep",
    shown: () => true,
    on: awake,
    flip: () => keepAwake(awake() ? null : 0),
  },
];

const SESSION_KEYWORDS: Record<string, string> = {
  lock: "lock screen, lock computer",
  suspend: "sleep, suspend, standby",
  logout: "log out, logout, sign out, sign off, end session",
  restart: "reboot, restart computer",
  poweroff: "shut down, shutdown, turn off computer, power down",
};

const words = (list: string) =>
  list
    .split(",")
    .map((word) => word.trim())
    .filter(Boolean);

interface ActionEntry extends Searchable {
  title: string;
  icon: string;
  run: () => void;
  shown: () => boolean;
}

const entry = (key: string, title: string, icon: string, keywords: string[], run: () => void, shown: () => boolean): ActionEntry =>
  searchable({ title, icon, run, shown }, key, title, keywords);

const ENTRIES: ActionEntry[] = [
  ...TOGGLES.flatMap((toggle) =>
    [false, true].map((on) =>
      entry(`action:${toggle.key}`, on ? toggle.turnOff : toggle.turnOn, toggle.icon, words(toggle.keywords), toggle.flip, () => toggle.shown() && toggle.on() === on),
    ),
  ),
  ...SESSION_ACTIONS.map(({ action, icon, label, availability }) =>
    entry(`action:${availability}`, label, icon, words(SESSION_KEYWORDS[action]!), () => runSession(action), () => true),
  ),
];

export class ActionResults {
  constructor(private readonly close: () => void) {}

  find(search: Query, launches: (key: string) => number): Ranked[] {
    return rank(ENTRIES, search, BIAS, launches)
      .filter(({ entry }) => entry.shown())
      .slice(0, LIMIT)
      .map(({ entry, score }) => ({ item: this.item(entry), score }));
  }

  private item({ key, title, icon, run }: ActionEntry): SearchItem {
    return {
      key,
      title,
      description: "",
      icon: symbolIcon(icon),
      activate: () => {
        recordLaunch(key);
        this.close();
        run();
      },
    };
  }
}
