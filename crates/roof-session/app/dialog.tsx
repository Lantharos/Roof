import { createSignal, onKey, onKeyRelease, post, quit, symbol, tw } from "@lantharos/adler";

import { palette } from "../../../app/palette.ts";
import { Checkbox } from "./checkbox.tsx";
import { CONTENT, shownSeconds, updateLabel, type Kind } from "./content.ts";
import { countdown } from "./countdown.ts";
import type { Session } from "./feeds.ts";
import { BusyApps, People } from "./lists.tsx";

const TOTAL_SECONDS = 60;
const INTERVAL = 10;

const button = tw("h-[41px] grow items-center justify-center rounded-full bg-button hover:bg-button-hover active:bg-button-pressed");

function kindOf(session: Session): Kind {
  return session.ending === "restart" && session.update?.scheduled ? "update-restart" : session.ending;
}

export function Dialog(props: { session: Session }) {
  const { session } = props;
  const content = CONTENT[kindOf(session)];
  const update = session.update;
  const offersUpdate = content.offersUpdate && !!update && (update.prepared || update.scheduled);
  const [checked, setChecked] = createSignal(offersUpdate && !session.batteryLow);
  const [alternate, setAlternate] = createSignal(false);
  const offersBootOptions = session.bootOptions && content.ending === "restart";

  const installs = () => (offersUpdate ? checked() && content.ending !== "logout" : content.installs);
  const end = (bootOptions: boolean) => post("session", { ending: content.ending, install: installs(), bootOptions });
  const left = countdown(TOTAL_SECONDS, () => end(false));
  const user = content.ending === "logout" ? session.user : null;
  const title = () => (content.titleWithUpdate && checked() ? content.titleWithUpdate : content.title(user));
  const description = () => content.description(shownSeconds(TOTAL_SECONDS, left(), INTERVAL), user);
  const warnsBattery = () => content.warnsBattery && session.batteryLow && (checked() || !!update?.scheduled);

  onKey((key) => {
    if (key.key === "Escape") quit();
    if (key.key.startsWith("Alt")) setAlternate(true);
  });
  onKeyRelease((key) => {
    if (key.key.startsWith("Alt")) setAlternate(false);
  });

  return (
    <view class="w-[392px] flex-col gap-6 p-6 rounded-3xl glass bg-glass-deep starting:opacity-0">
      <view class="flex-col gap-4">
        <view class="flex-col gap-2">
          <view class="size-11 mb-2 items-center justify-center rounded-[14px] bg-hover">
            <image class="size-[22px]" src={symbol(content.icon)} fit="contain" tint={palette.ink} />
          </view>
          <view class="text-[19px] font-semibold text-ink">{title}</view>
          <view class="text-sm text-muted">{description}</view>
          {offersUpdate && <Checkbox label={updateLabel(update.version)} checked={checked} toggle={() => setChecked(!checked())} />}
          {() => warnsBattery() && <view class="text-sm text-warning bg-warning-wash">The battery is low. Plug in before installing updates.</view>}
        </view>
        {session.apps.length > 0 && <BusyApps apps={session.apps} />}
        {content.listsPeople && session.people.length > 0 && <People people={session.people} />}
      </view>
      <view class="flex gap-3">
        <view style={button} onClick={quit}>
          <view class="text-sm font-medium text-ink">Cancel</view>
        </view>
        {() =>
          offersBootOptions && alternate() ? (
            <view style={button} onClick={() => end(true)}>
              <view class="text-sm font-medium text-ink">Restart to startup options</view>
            </view>
          ) : (
            <view style={button} onClick={() => end(false)}>
              <view class="text-sm font-medium text-ink">{content.confirm}</view>
            </view>
          )
        }
      </view>
    </view>
  );
}
