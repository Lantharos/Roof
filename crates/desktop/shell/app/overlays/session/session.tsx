import type { LayerPlace } from "@lantharos/adler";

import { Dialog } from "./dialog.tsx";
import { session } from "./feeds.ts";

const PLACE: LayerPlace = { level: "overlay", anchor: ["top", "right", "bottom", "left"], width: 0, height: 0, exclusiveZone: -1, keyboard: "exclusive" };

export function SessionDialog() {
  return () => {
    const found = session();
    return (
      found && (
        <layer class="w-full h-full items-center justify-center bg-lightbox starting:opacity-0" place={PLACE}>
          <Dialog session={found} />
        </layer>
      )
    );
  };
}
