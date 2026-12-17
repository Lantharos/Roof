import { createMemo, createSignal, type Color } from "@lantharos/adler";
import { accent } from "../../../../../app/accent.ts";
import { t } from "../../../../../app/i18n/index.ts";
import { PARTS, PLACES, type Part, type Place, type Places } from "../../../../../app/lock.ts";
import { palette } from "../../../../../app/palette.ts";
import { desktop } from "../feeds.ts";
import { openWidgets } from "../extensions/widgets/picker.tsx";
import { apply, change, display, home, pref, section, type Value, type Values } from "./state.ts";

const sections = ["home-wallpaper", "home-colour", "home-themes", "home-taskbar", "home-glass", "home-icons", "home-lock"];
const shades = ["#ec6c5c", "#e0a458", "#c6b345", "#42a57d", "#3696d8", "#7066ce", "#ad5cc8", "#de628d"];
const backgrounds = ["Brass", "Ink", "Mist", "Night", "Paper", "Sand"];
const picture = (name: string) => "/usr/share/backgrounds/luft/Luft/" + name + ".jpg";

function Button(props: { label: string; run: () => void; active?: () => boolean; primary?: boolean }) {
  return <view class="rounded-full px-3 py-2 text-[13px] font-medium hover:bg-fill-12" onClick={props.run}
    style={() => ({
      background: props.primary ? accent.button : props.active?.() ? palette.plate : undefined,
      color: props.primary ? accent.onButton : palette.ink,
    })}>{props.label}</view>;
}

function Choices(key: string, values: Value[], initial: Value, labels: string[]) {
  return <view class="items-center gap-1">
    {values.map((value, i) => <Button label={t(labels[i]!)} active={() => pref(key, initial) === value}
      run={() => apply({ [key]: value })} />)}
  </view>;
}

function Toggle({ name, label, initial = true }: { name: string; label: string; initial?: boolean }) {
  const set = () => !!pref(name, initial);
  return <Button label={label} active={set} run={() => apply({ [name]: !set() })} />;
}

function Wallpaper() {
  const [target, use] = createSignal("both");
  const choose = (uri: string) => apply({
    ...(target() !== "dark" && {wallpaper: uri, "live-wallpaper": ""}),
    ...(target() !== "light" && {"wallpaper-dark": uri, "live-wallpaper-dark": ""}),
    "wallpaper-shuffle": "",
  });
  return <view class="flex-col gap-2 items-center" onFiles={{ drop: uris => {
    const path = uris[0];
    if (path && /^file:\/\/\/.*\.(png|jpe?g|webp|avif)$/i.test(path)) choose(path);
  } }}>
    <view class="gap-2">
      {backgrounds.map(name => <view class="rounded-xl overflow-hidden" onClick={() => choose("file://" + picture(name))}
        style={() => ({ borderWidth: 2, borderColor: desktop()?.wallpaper === picture(name) ? accent.primary : "#00000000" })}>
        <image class="w-[88px] h-[62px]" src={picture(name)} fit="cover" />
      </view>)}
    </view>
    <view class="items-center gap-2">
      {["home-both", "home-light", "home-dark"].map(key => <Button active={() => key.slice(5) === target()} run={() => use(key.slice(5))} label={t(key)} />)}
      {Choices("picture-options", ["zoom", "scaled", "spanned"], "zoom", ["home-fill", "home-fit", "home-span"])}
      <Button label={t("home-shuffle")} active={() => !!pref("wallpaper-shuffle")} run={() =>
        apply({"wallpaper-shuffle": pref("wallpaper-shuffle") ? "" : "/usr/share/backgrounds/luft/Luft"})} />
    </view>
    <view class="text-xs text-quiet">{t("home-drop")}</view>
  </view>;
}

function Colour() {
  function swatch(color: Color) {
    return <view class="rounded-full size-7" style={() => ({
      background: color, borderWidth: 2,
      borderColor: pref("accent") === "custom" && pref("accent-color") === color ? palette.ink : "#00000000",
    })} onClick={() => apply({ accent: "custom", "accent-color": String(color) })} />;
  }
  return <>
    <view class="items-center gap-2">
      {Choices("scheme", ["default", "prefer-dark"], desktop()?.dark ? "prefer-dark" : "default", ["home-light", "home-dark"])}
      <Button label={t("home-auto")} active={() => pref("dark-schedule", "off") !== "off"} run={() => apply({ "dark-schedule": pref("dark-schedule", "off") === "off" ? "sunset" : "off" })} />
      <Toggle name="theme-apps" label={t("home-apps")} initial={false} />
      <Toggle name="pure-black" label={t("home-pure-black")} initial={false} />
      <Toggle name="rounded-window-corners" label={t("home-rounded-window-corners")} />
    </view>
    <view class="items-center gap-2">
      {Choices("accent", ["wallpaper", "white"], "wallpaper", ["home-wallpaper", "home-white"])}
      {shades.map(swatch)}
    </view>
  </>;
}

function Glass() {
  const [part, select] = createSignal("surfaces");
  return <>
    <view class="items-center gap-1">
      {["home-surfaces", "home-taskbar", "home-windows", "home-see-through", "home-widgets"].map(key =>
        <Button active={() => part() === key.slice(5)} run={() => select(key.slice(5))} label={t(key)} />)}
    </view>
    <view class="items-center gap-3">
      {() => Choices("glass/" + part(), ["luca", "maris", "rina"], "luca", ["home-luca", "home-maris", "home-rina"])}
      {Choices("glass/blurs", ["wallpaper", "everything"], "wallpaper", ["home-wallpaper", "home-everything"])}
    </view>
  </>;
}

function Taskbar() {
  return <>
    <view class="items-center gap-3">
      <Toggle name="taskbar-show-pinned" label={t("home-pinned")} />
      <Toggle name="taskbar-badges" label={t("home-badges")} />
      {Choices("taskbar-displays", ["all", "primary"], "all", ["home-all", "home-primary"])}
    </view>
    <view class="items-center gap-3">
      {Choices("taskbar-style", ["bar", "floating", "separate"], "bar", ["home-bar", "home-floating", "home-separate"])}
      {Choices("taskbar-look", ["glass", "solid", "transparent", "accent"], "glass", ["home-glass", "home-solid", "home-transparent", "home-accent"])}
    </view>
    <view class="items-center gap-3">
      {Choices("taskbar-size", [40, 48, 56], 48, ["home-small", "home-medium", "home-large"])}
      {Choices("taskbar-auto-hide", ["never", "windows", "always"], "never", ["home-visible", "home-dodge", "home-hide"])}
    </view>
  </>;
}

function Icons() {
  return <>
    <view class="items-center">
      <Toggle name="desktop/icons" label={t("home-icons")} initial={false} />
      <Toggle name="desktop/home" label={t("home-folder")} />
      <Toggle name="desktop/trash" label={t("home-trash")} />
      <Toggle name="desktop/drives" label={t("home-drives")} />
      <Toggle name="desktop/network" label={t("home-network")} />
    </view>
    <view class="items-center gap-3">
      {Choices("desktop/size", ["small", "medium", "large"], "medium", ["home-small", "home-medium", "home-large"])}
      {Choices("desktop/arrangement", ["grid", "free"], "grid", ["home-grid", "home-free"])}
      {Choices("desktop/sort", ["name", "kind", "modified"], "name", ["home-name", "home-kind", "home-modified"])}
    </view>
  </>;
}

const lockKeys = { clock: "lock-screen-clock-place", signIn: "lock-screen-sign-in-place", widgets: "lock-screen-widgets-place" };
const initialPlaces: Places = { clock: "top-center", signIn: "bottom-center", widgets: "middle-center" };

function Position({ part, label }: { part: Part; label: string }) {
  const current = (item: Part) => pref(lockKeys[item], initialPlaces[item]);
  const move = (place: Place) => {
    const displaced = PARTS.find(other => current(other) === place);
    if (displaced === part) return;
    const changes: Values = { [lockKeys[part]]: place };
    if (displaced) changes[lockKeys[displaced]] = current(part);
    apply(changes);
  };
  return <view class="items-center gap-3">
    <view class="text-[13px] font-medium">{label}</view>
    <view class="flex-col gap-1 items-start">
      {["top", "middle", "bottom"].map(row => <view class="gap-1">
        {PLACES.filter(place => place.startsWith(row)).map(place =>
          <view class="w-6 h-4 items-center justify-center rounded-md hover:bg-fill-34" onClick={() => move(place)}
            style={() => ({ background: current(part) === place ? accent.button : palette["fill-20"] })}>
            {() => current(part) === place && <view class="size-1.5 rounded-full" style={{ background: accent.onButton }} />}
          </view>
        )}
      </view>)}
    </view>
  </view>;
}

function Lock() {
  return <>
    {Choices("lock-screen-material", ["frosted", "fluted", "luca", "maris", "rina", "clear"], "frosted", ["home-frosted", "home-fluted", "home-luca", "home-maris", "home-rina", "home-transparent"])}
    {Choices("lock-screen-clock", ["monument", "centered", "stacked", "serif", "heavy", "thin"], "monument", ["home-monument", "home-centered", "home-stacked", "home-serif", "home-heavy", "home-thin"])}
    <view class="items-center gap-3">
      {Choices("lock-screen-clock-size", [0.4, 0.6, 0.85], 0.6, ["home-small", "home-medium", "home-large"])}
      {Choices("lock-screen-date", ["above", "below"], "above", ["home-above", "home-below"])}
    </view>
    <view class="items-center gap-6">
      <Position part="clock" label={t("home-clock")} />
      <Position part="signIn" label={t("home-sign-in")} />
      {() => pref("lock-screen-material", "frosted") !== "clear" &&
        Choices("lock-screen-transition", ["fade", "slide"], "fade", ["home-fade", "home-slide"])}
    </view>
  </>;
}

export function Customise() {
  const id = createMemo(() => display()!.id);
  return <layer class="w-full h-full items-center justify-center" place={() => ({
    output: id(), level: "top", width: 680, height: section() === "lock" ? 330 : 260, exclusiveZone: 0, anchor: ["bottom"],
    keyboard: "exclusive", margin: [0, 0, 16, 0],
  })} onKey={key => {
    if (key.key === "Escape") change("cancel");
    if (key.key === "Return") change("done");
  }}>
    <view class="flex-col items-center gap-3 p-4 rounded-3xl glass bg-glass text-ink w-full h-full">
      <view class="items-center gap-2">
        {sections.map(key => <Button label={t(key)} active={() => "home-" + section() === key} run={() => change("edit", key.slice(5))} />)}
      </view>
      <view class="flex-col grow items-center justify-center gap-2">
        {() => {
          switch (section()) {
            case "taskbar": return <Taskbar />;
            case "glass": return <Glass />;
            case "icons": return <Icons />;
            case "lock": return <Lock />;
            case "colour": return <Colour />;
            case "themes": return <Themes />;
            default: return <Wallpaper />;
          }
        }}
      </view>
      <view class="items-center gap-2 w-full">
        <Button label={t("widgets-add")} run={() => openWidgets(id())} />
        <view class="grow" />
        <Button label={t("home-cancel")} run={() => change("cancel")} />
        <Button label={t("home-done")} run={() => change("done")} primary />
      </view>
    </view>
  </layer>;
}

function Themes() {
  return <view class="items-center gap-3">
    {(home()?.themes ?? []).map(theme => {
      const path = String(theme.settings.wallpaper || "file://" + picture("Sand")).replace(/^file:\/\//, "");
      return <view class="flex-col items-center p-1 gap-1 rounded-xl hover:bg-fill-12" onClick={() => apply(theme.settings)}>
        <view class="rounded-lg overflow-hidden">
          <image class="w-[108px] h-[60px]" src={path} fit="cover" />
        </view>
        <view class="text-[13px] text-ink">{theme.name}</view>
      </view>;
    })}
  </view>;
}
