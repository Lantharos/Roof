const WHEEL_STEP = 15;
export const WHEEL_NOTCH = 10;

export function wheelSteps(step: (steps: number) => void, size = WHEEL_STEP): (delta: number) => void {
  let wheel = 0;
  return (delta) => {
    wheel += delta;
    const steps = Math.trunc(wheel / size);
    if (steps === 0) return;
    wheel -= steps * size;
    step(steps);
  };
}
