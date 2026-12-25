import { createEffect, createMemo, createSignal, For, untrack, type Style } from "@lantharos/adler";

import type { MenuEntry } from "../../../../../../app/menu/entries.ts";
import { MenuAnchor, type MenuAt } from "../../../../../../app/menu/anchor.tsx";
import { Tile } from "./tile.tsx";
import type { TileSpec } from "./tiles.tsx";

const GAP = 8;
const LIFT_DISTANCE = 10;

interface Slot {
  x: number;
  y: number;
  width: number;
}

interface Held extends Slot {
  id: string;
}

interface Arrangement {
  slots: Map<string, Slot>;
  menuY: number;
  height: number;
}

export interface GridProps {
  tiles: () => TileSpec[];
  expanded: () => string | null;
  setExpanded: (id: string | null) => void;
  reorder: (ids: string[]) => void;
  tileMenu: (tile: TileSpec) => MenuEntry[];
}

export function Grid(props: GridProps) {
  const [width, setWidth] = createSignal(0);
  const [rowHeight, setRowHeight] = createSignal(97);
  const [menuHeight, setMenuHeight] = createSignal(0);
  const [held, setHeld] = createSignal<Held | null>(null);
  const [preview, setPreview] = createSignal<string[] | null>(null);
  const [menuAt, setMenuAt] = createSignal<(MenuAt & { id: string }) | null>(null);

  const order = () => preview() ?? props.tiles().map((tile) => tile.id);
  const stored = createMemo(() => props.tiles().map((tile) => tile.id).join());
  createEffect(() => {
    stored();
    if (!untrack(held)) setPreview(null);
  });
  const byId = createMemo(() => new Map(props.tiles().map((tile) => [tile.id, tile])));
  const open = () => {
    const id = props.expanded();
    return id && byId().get(id)?.menu ? id : null;
  };
  const openMenu = createMemo(() => {
    const id = open();
    return id ? byId().get(id)?.menu : undefined;
  });

  const arrangement = createMemo<Arrangement>(() => {
    const full = width();
    const half = Math.floor((full - GAP) / 2);
    const height = rowHeight();
    const slots = new Map<string, Slot>();
    let y = 0;
    const pairUp = (ids: string[]) => {
      for (let index = 0; index < ids.length; index += 2) {
        const [first, second] = ids.slice(index, index + 2);
        slots.set(first!, { x: 0, y, width: second ? half : full });
        if (second) slots.set(second, { x: full - half, y, width: half });
        y += height + GAP;
      }
    };
    const ids = order();
    const expanded = open();
    let menuY = 0;
    if (expanded && ids.includes(expanded)) {
      const index = ids.indexOf(expanded);
      const rowStart = index - (index % 2);
      pairUp(ids.slice(0, rowStart));
      slots.set(expanded, { x: 0, y, width: full });
      menuY = y + height + GAP;
      y = menuY + menuHeight() + GAP;
      pairUp([...ids.slice(rowStart, index), ...ids.slice(index + 1)]);
    } else {
      pairUp(ids);
    }
    return { slots, menuY, height: Math.max(0, y - GAP) };
  });

  const nearest = (x: number, y: number) => {
    let best = "";
    let distance = Infinity;
    for (const [id, slot] of arrangement().slots) {
      const away = Math.hypot(slot.x + slot.width / 2 - x, slot.y + rowHeight() / 2 - y);
      if (away < distance) [best, distance] = [id, away];
    }
    return best;
  };

  const dragFor = (id: string) => {
    let origin: Slot | null = null;
    const drop = () => {
      origin = null;
      setHeld(null);
    };
    const cancel = () => {
      if (!origin) return;
      drop();
      setPreview(null);
    };
    const lift = () => {
      props.setExpanded(null);
      origin = untrack(() => arrangement().slots.get(id)!);
      setPreview(order());
    };
    return {
      move: (dx: number, dy: number) => {
        if (!origin && Math.hypot(dx, dy) < LIFT_DISTANCE) return;
        if (!origin) lift();
        const x = origin!.x + dx;
        const y = origin!.y + dy;
        setHeld({ id, x, y, width: origin!.width });
        const target = nearest(x + origin!.width / 2, y + rowHeight() / 2);
        const ids = order();
        if (target === id || !target) return;
        const without = ids.filter((other) => other !== id);
        without.splice(ids.indexOf(target), 0, id);
        setPreview(without);
      },
      end: () => {
        if (!origin) return;
        const ids = preview();
        if (ids) props.reorder(ids);
        drop();
      },
      cancel,
    };
  };

  const placed = (id: string): Style => {
    const slot = arrangement().slots.get(id) ?? { x: 0, y: 0, width: 0 };
    const lifted = held();
    const dragging = lifted?.id === id;
    const { x, y, width } = dragging ? lifted : slot;
    return {
      position: "absolute", inset: [y, null, null, x], width, layoutId: `quick-tile-${id}`,
      ...(dragging && { settle: "follow" }),
    };
  };

  return (
    <view
      style={() => ({ position: "relative", width: "100%", height: arrangement().height, layoutId: "quick-grid" })}
      onLayout={(measured) => setWidth(measured)}
    >
      <For each={() => props.tiles()} by={(tile) => tile.id}>
        {(tile) => (
          <view
            style={() => placed(tile().id)}
            onDrag={dragFor(tile().id)}
            onLayout={(_, measured) => setRowHeight(measured)}
          >
            <Tile
              icon={tile().icon}
              title={tile().title}
              subtitle={tile().subtitle}
              checked={tile().checked}
              lifted={() => held()?.id === tile().id}
              open={() => open() === tile().id}
              hasMenu={() => !!tile().menu}
              press={tile().press}
              more={() => props.setExpanded(open() === tile().id ? null : tile().id)}
              menu={(x, y) => setMenuAt({ id: tile().id, x, y, entries: () => props.tileMenu(tile()) })}
            />
            {() => {
              const at = menuAt();
              return at?.id === tile().id && <MenuAnchor at={at} close={() => setMenuAt(null)} />;
            }}
          </view>
        )}
      </For>
      {() => {
        const menu = openMenu();
        return (
          menu && (
            <view
              style={() => ({ position: "absolute", inset: [arrangement().menuY, 0, null, 0], layoutId: "quick-tile-menu" })}
              onLayout={(_, measured) => setMenuHeight(measured)}
            >
              {menu()}
            </view>
          )
        );
      }}
    </view>
  );
}

