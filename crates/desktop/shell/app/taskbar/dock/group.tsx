import type { Slot } from "./dock.tsx";
import { Element } from "../elements.tsx";
import { vertical } from "../frame/place.ts";

const GAP = 2;
const TOUCH_GAP = 5;

export function Group(props: { elements: string[]; slot: Slot; touch: boolean }) {
  const across = vertical(props.slot.edge);
  const gap = props.touch ? TOUCH_GAP : GAP;
  return (
    <view style={{ direction: across ? "column" : "row", align: "center", gap }}>
      {props.elements.map((name, index) => (
        <Element name={name} slot={{ ...props.slot, order: [...props.slot.order, index] }} vertical={across} gap={gap} />
      ))}
    </view>
  );
}
