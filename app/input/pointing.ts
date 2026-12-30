/** Chooses what the pointer is moved onto, leaving out whatever opens or scrolls under it while it rests. */
export function pointing() {
  let arrived = false;
  let active = false;
  return {
    onto(choose: () => void) {
      return {
        onHover(over: boolean) {
          if (over && active) choose();
        },
        onMove() {
          if (arrived) {
            active = true;
            choose();
          }
          arrived = true;
        },
      };
    },
    use: () => { active = true; },
    rest: () => { active = false; },
  };
}
