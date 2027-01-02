import { createMemo } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";
import { t } from "../../../../../../../app/i18n/index.ts";
import { airplane, desktop } from "../../../feeds.ts";
import { awake, keepAwake } from "../../../panels/quick/pages/power.tsx";
import { nightLightOn, toggleNightLight } from "../../../panels/quick/pages/night-light.tsx";
import { act, bluez, nightLight, radios, wifi, writeSetting } from "../../../panels/quick/state.ts";
import { run, ACTIONS } from "../../launch.ts";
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
    turnOn: "start-switch-to-dark-style",
    turnOff: "start-switch-to-light-style",
    keywords: "dark style, dark mode, dark theme, light style, light mode, light theme",
    shown: () => true,
    on: () => desktop()?.dark ?? false,
    flip: () => writeSetting("/org/gnome/desktop/interface/color-scheme", desktop()?.dark ? "'default'" : "'prefer-dark'"),
  },
  {
    key: "night-light",
    icon: "night-light",
    turnOn: "start-night-light-on",
    turnOff: "start-night-light-off",
    keywords: "night light, warm colours, blue light",
    shown: () => nightLight()?.available ?? false,
    on: nightLightOn,
    flip: toggleNightLight,
  },
  {
    key: "airplane-mode",
    icon: "airplane-mode",
    turnOn: "start-airplane-on",
    turnOff: "start-airplane-off",
    keywords: "airplane mode, flight mode, radios",
    shown: () => radios() ?? false,
    on: () => airplane() ?? false,
    flip: () => post("key", { name: "rfkill" }),
  },
  {
    key: "do-not-disturb",
    icon: "notifications-disabled",
    turnOn: "start-turn-on-do-not-disturb",
    turnOff: "start-turn-off-do-not-disturb",
    keywords: "do not disturb, dnd, focus, quiet, silence notifications, mute notifications",
    shown: () => true,
    on: () => desktop()?.showBanners === false,
    flip: () => writeSetting("/org/gnome/desktop/notifications/show-banners", desktop()?.showBanners === false ? "true" : "false"),
  },
  {
    key: "wifi",
    icon: "network-wireless",
    turnOn: "start-turn-on-wi-fi",
    turnOff: "start-turn-off-wi-fi",
    keywords: "wifi, wi-fi, wireless, wlan",
    shown: () => wifi()?.available ?? false,
    on: () => wifi()?.enabled ?? false,
    flip: () => act("wifi", { on: !wifi()?.enabled }),
  },
  {
    key: "bluetooth",
    icon: "bluetooth-active",
    turnOn: "start-turn-on-bluetooth",
    turnOff: "start-turn-off-bluetooth",
    keywords: "bluetooth",
    shown: () => bluez()?.available ?? false,
    on: () => bluez()?.powered ?? false,
    flip: () => act("bluetooth", { on: !bluez()?.powered }),
  },
  {
    key: "keep-awake",
    icon: "view-reveal",
    turnOn: "start-keep-awake",
    turnOff: "start-stop-keeping-awake",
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

const entries = createMemo<ActionEntry[]>(() => [
  ...TOGGLES.flatMap((toggle) =>
    [false, true].map((on) =>
      entry(`action:${toggle.key}`, t(on ? toggle.turnOff : toggle.turnOn), toggle.icon, words(toggle.keywords), toggle.flip, () => toggle.shown() && toggle.on() === on),
    ),
  ),
  ...ACTIONS.map(({ action, icon, label }) =>
    entry(`action:${action}`, t(label), icon, words(SESSION_KEYWORDS[action]!), () => run(action), () => true),
  ),
]);

export class ActionResults {
  constructor(private readonly close: () => void) {}

  find(search: Query, launches: (key: string) => number): Ranked[] {
    return rank(entries(), search, BIAS, launches)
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
