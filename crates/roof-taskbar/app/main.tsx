import { controlToplevel, render, toplevels, tw, type Toplevel } from "@lantharos/adler";

const idle = tw("size-10 rounded-xl items-center justify-center hover:bg-raised active:bg-pressed");
const focused = tw("size-10 rounded-xl items-center justify-center bg-raised hover:bg-lifted active:bg-pressed");
const dot = tw("w-1.5 h-1 rounded-full bg-quiet");
const focusedDot = tw("w-4 h-1 rounded-full bg-accent");

function Task(props: { task: Toplevel }) {
  const { task } = props;
  const toggle = () => controlToplevel(task.id, task.activated ? "minimize" : "activate");
  return (
    <view class="flex-col items-center gap-0.5">
      <view style={task.activated ? focused : idle} onClick={toggle}>
        {task.icon ? (
          <image class="size-7" src={task.icon} fit="contain" />
        ) : (
          <view class="text-sm font-semibold text-ink">{task.name.slice(0, 1).toUpperCase()}</view>
        )}
      </view>
      <view style={task.activated ? focusedDot : dot} />
    </view>
  );
}

function Taskbar() {
  return (
    <view class="w-full h-full items-center justify-center pb-2">
      {() =>
        toplevels().length > 0 && (
          <view class="flex gap-0.5 px-1.5 pt-1.5 pb-0.5 rounded-2xl glass bg-surface/70">
            {toplevels().map((task) => <Task task={task} />)}
          </view>
        )
      }
    </view>
  );
}

render(() => <Taskbar />);
