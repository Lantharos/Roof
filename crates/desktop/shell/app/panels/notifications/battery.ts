import { createEffect } from "@lantharos/adler";
import { post } from "@lantharos/adler/shell";
import { t } from "../../../../../../app/i18n/index.ts";
import { battery } from "../../feeds.ts";

const names: Record<number, string> = {
  5: "battery-device-mouse", 6: "battery-device-keyboard", 8: "battery-device-phone",
  10: "battery-device-tablet", 12: "battery-device-controller", 13: "battery-device-pen",
  14: "battery-device-touchpad", 17: "battery-device-headset", 18: "battery-device-speaker",
  19: "battery-device-headphones", 22: "battery-device-remote",
};
const repeat = 6 * 60 * 60 * 1000;
const reached = (value: number) => value <= 10 ? 10 : value <= 20 ? 20 : Infinity;

export function followBatteries() {
  const warnings = new Map<string, { level: number; last: number; time: number }>();
  createEffect(() => {
    for (const item of battery()?.peripherals ?? []) {
      const device = item.id;
      const prior = warnings.get(device);
      if (item.state === 1 || item.state === 4) {
        if (prior && prior.level !== Infinity) {
          post("notice", { key: device });
          prior.level = Infinity;
        }
        continue;
      }
      if (item.state !== 2) continue;
      const level = reached(item.percent);
      if (prior && item.percent >= prior.level + 5) prior.level = level;
      if (level >= (prior?.level ?? Infinity)) continue;
      const time = Date.now();
      if (prior && prior.last <= level && time - prior.time < repeat) {
        prior.level = level;
        continue;
      }
      warnings.set(device, { level, last: level, time });
      const name = (item.kind !== 13 && item.name.trim()) || t(names[item.kind] ?? "battery-device-other");
      post("notice", { key: device, icon: "battery-low-symbolic", sound: "low-battery", source: t("quick-settings-battery"),
        title: t(level === 10 ? "battery-device-very-low" : "battery-device-low", { name }),
        body: t("battery-device-left", { percent: item.percent }),
      });
    }
  });
}
