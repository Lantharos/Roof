const NOTCH = 15;

export function wheelSteps(step: (steps: number) => void): (delta: number) => void {
  let wheel = 0;
  return (delta) => {
    wheel += delta;
    const steps = Math.trunc(wheel / NOTCH);
    if (steps === 0) return;
    wheel -= steps * NOTCH;
    step(steps);
  };
}
