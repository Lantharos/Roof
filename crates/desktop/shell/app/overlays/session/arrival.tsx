import { after, createEffect, createMemo, createSignal, For, untrack } from "@lantharos/adler";
import { feed, outputs, revealSession } from "@lantharos/adler/shell";

import { backdrop, Frost, Lifted, liftTime, paintBackdrop } from "../../../../../../app/look/frost.tsx";
import { laidOut } from "../../../../../../app/session/startup.ts";
import { desktop } from "../../feeds.ts";

const SETTLE_MS = 120;
const REVEAL_MS = 50;

export const signedIn = feed<boolean>("signedIn");

/** Takes over from the login screen under the same frosted picture, and lifts it once the desktop is drawn. */
export function Arrival() {
  const [lifting, setLifting] = createSignal(false);
  const [arrived, setArrived] = createSignal(false);
  const look = () => desktop()?.lockLook;
  const main = () => outputs().find((output) => output.main) ?? outputs()[0];
  const starting = createMemo(() => !!signedIn() && !!look() && !!main());
  const covering = createMemo(() => starting() && untrack(look)!.material !== "clear");
  const covered = createMemo(() => covering() && !!backdrop());

  createEffect(() => {
    if (covering()) untrack(() => paintBackdrop(main()!, desktop()!));
  });
  createEffect(() => {
    if (!starting() || !laidOut() || (covering() && !covered())) return;
    after(SETTLE_MS, () => {
      revealSession();
      after(REVEAL_MS, () => setLifting(true));
      after(REVEAL_MS + liftTime(look()), () => setArrived(true));
    });
  });

  return () =>
    covered() && !arrived() && (
      <For each={outputs} by={(output) => output.id}>
        {(output) => (
          <layer
            class="w-full h-full relative"
            place={() => ({ output: output().id, level: "overlay", anchor: ["top", "right", "bottom", "left"], width: 0, height: 0, exclusiveZone: -1, input: false })}
          >
            <Lifted lifting={lifting} look={look} height={() => output().height} scale={1.04}>
              <Frost still={() => true} />
            </Lifted>
          </layer>
        )}
      </For>
    );
}
