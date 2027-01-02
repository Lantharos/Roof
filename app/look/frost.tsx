import { after, createEffect, createSignal, For, tw, untrack, type Accessor, type Child, type Style } from "@lantharos/adler";
import { feed, post } from "@lantharos/adler/shell";

const CROSS_FADE_MS = 1000;
const FADE_MS = 560;
const SLIDE_MS = 720;
const SLIDE_PAST = 1.02;

export interface FrostLook {
  transition: "fade" | "slide";
  material: string;
  clockColor: string;
  picture: string | null;
  places: { clock: string };
}

interface Dressed {
  dark: boolean;
  wallpaper: string | null;
  wallpaperFocus: [number, number] | null;
  lockLook: FrostLook;
}

export const backdrop = feed<{ picture: string | null; clock: string }>("backdrop");

export function paintBackdrop({ width, height }: { width: number; height: number }, { dark, wallpaper, wallpaperFocus, lockLook }: Dressed) {
  const { material, clockColor, places, picture } = lockLook;
  post("backdrop", { width, height, dark, picture: picture ?? wallpaper, focus: picture ? null : wallpaperFocus, material, clockColor, clockPlace: places.clock });
}

/** The frosted pictures shown, the last one fading in over the one before. */
function shownPictures() {
  const [pictures, setPictures] = createSignal<string[]>([]);
  createEffect(() => {
    const picture = backdrop()?.picture ?? null;
    untrack(() => {
      if (!picture) return setPictures([]);
      const shown = pictures();
      if (shown.at(-1) === picture) return;
      setPictures([...shown.slice(-1), picture]);
      after(CROSS_FADE_MS, () => pictures().at(-1) === picture && setPictures([picture]));
    });
  });
  return pictures;
}

export function Frost({ still }: { still: Accessor<boolean> }) {
  const pictures = shownPictures();
  return (
    <view class="absolute inset-0 bg-paper" style={() => (still() ? {} : tw("starting:scale-[1.04] ease-smooth"))}>
      <For each={pictures} by={(picture) => picture}>
        {(picture) => <image class="absolute inset-0" style={untrack(still) ? {} : tw("starting:opacity-0 ease-smooth")} src={picture()} fit="cover" />}
      </For>
    </view>
  );
}

interface LiftedProps {
  lifting: Accessor<boolean>;
  look: Accessor<FrostLook | undefined>;
  height: Accessor<number>;
  scale: number;
  /** How much of the fade's time this part takes. */
  share?: number;
  children: Child;
}

const slides = (look: FrostLook | undefined) => look?.transition === "slide" && look.material !== "clear";

export const liftTime = (look: FrostLook | undefined) => (slides(look) ? SLIDE_MS : FADE_MS);

/** Pulls what covers the session up off the screen, or fades it away. */
export function Lifted(props: LiftedProps) {
  const sliding = () => slides(props.look());
  const style = (): Style => ({
    position: "absolute",
    inset: [0, 0, 0, 0],
    opacity: props.lifting() && !sliding() ? 0 : 1,
    scale: props.lifting() && !sliding() ? props.scale : 1,
    y: props.lifting() && sliding() ? -props.height() * SLIDE_PAST : 0,
    settle: "smooth",
    settleDuration: sliding() ? SLIDE_MS : FADE_MS * (props.share ?? 1),
  });
  return <view style={style}>{props.children}</view>;
}
