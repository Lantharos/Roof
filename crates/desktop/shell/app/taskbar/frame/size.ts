export const TRAY_ICON_SIZE = 16;

const SMALLEST = 40;
const LARGEST = 56;
const DETENTS = [SMALLEST, 48, LARGEST];

const ANCHORS = {
  button: [34, 40, 48],
  icon: [26, 28, 32],
  artwork: [21, 25, 30],
  plate: [22, 28, 34],
  buttonRadius: [10, 12, 14],
  padding: [6, 8, 10],
  trayPadding: [6, 7, 10],
  clock: [12, 12, 13],
  verticalClock: [11, 11, 12],
};

export type TaskbarSize = { thickness: number } & Record<keyof typeof ANCHORS, number>;

function between(values: number[], thickness: number): number {
  const upper = Math.min(DETENTS.length - 1, Math.max(1, DETENTS.findIndex((detent) => detent >= thickness)));
  const [from, to] = [DETENTS[upper - 1]!, DETENTS[upper]!];
  const progress = (thickness - from) / (to - from);
  return values[upper - 1]! + (values[upper]! - values[upper - 1]!) * progress;
}

export function taskbarSize(stored: number): TaskbarSize {
  const thickness = Math.min(LARGEST, Math.max(SMALLEST, Math.round(stored)));
  const at = (values: number[]) => Math.round(between(values, thickness));
  const around = Math.round((thickness - between(ANCHORS.button, thickness)) / 2);
  return {
    thickness,
    button: thickness - around * 2,
    icon: at(ANCHORS.icon),
    artwork: at(ANCHORS.artwork),
    plate: at(ANCHORS.plate),
    buttonRadius: at(ANCHORS.buttonRadius),
    padding: at(ANCHORS.padding),
    trayPadding: at(ANCHORS.trayPadding),
    clock: Math.round(between(ANCHORS.clock, thickness) * 4) / 4,
    verticalClock: Math.round(between(ANCHORS.verticalClock, thickness) * 4) / 4,
  };
}
