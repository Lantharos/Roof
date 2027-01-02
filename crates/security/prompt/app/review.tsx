import { post } from "@lantharos/adler/shell";

import { t } from "../../../../app/i18n/index.ts";
import { Dialog } from "./dialog.tsx";
import type { Launcher } from "./feeds.ts";
import { askingApp } from "./polkit/asking.ts";
import { List } from "./portal/rows.tsx";

type Value = string | number | boolean | null;
type Unit = "seconds" | "milliseconds" | "pixels";
interface Change {
  title: string;
  page: string | null;
  note: string | null;
  unit: Unit | null;
  from: Value;
  to: Value;
}

interface MachineRequest {
  machine: string;
  action: keyof typeof questions;
  detail: string;
  account?: string | null;
  folder?: string | null;
  environment?: string[];
  input?: boolean;
}

const questions = {
  stop: "machines-review-stop",
  delete: "machines-review-delete",
  run: "machines-review-run",
  read: "machines-review-read",
  write: "machines-review-write",
  open: "machines-review-open",
  copy: "machines-review-copy",
  drive: "machines-review-drive",
  restore: "machines-review-restore",
  change: "machines-review-change",
} as const;

export type ReviewPrompt = { launchers: Launcher[] } & (
  | { kind: "changes"; administrator: boolean; rows: Change[] }
  | ({ kind: "machine" } & MachineRequest)
);

function words(value: Value, unit: Unit | null) {
  if (value == null) return t("changes-unknown");
  if (typeof value === "boolean") return value ? t("changes-on") : t("changes-off");
  if (typeof value === "number") {
    if (unit === "seconds") return t("changes-seconds", { count: value });
    if (unit === "milliseconds") return t("changes-milliseconds", { count: value });
    if (unit === "pixels") return t("changes-pixels", { count: value });
  }
  return String(value);
}

function Setting({ change }: { change: Change }) {
  const { title, page, from, to, unit, note } = change;
  return (
    <view class="shrink-0 flex-col px-3 py-2 gap-1 rounded-xl bg-row">
      <view class="text-sm font-medium text-ink">{page ? t("changes-setting", { page, setting: title }) : title}</view>
      <view class="text-[13px] text-muted">{t("changes-from-to", { from: words(from, unit), to: words(to, unit) })}</view>
      {note && <view class="text-[13px] text-muted">{note}</view>}
    </view>
  );
}

function MachineDetail({ request }: { request: MachineRequest }) {
  const { action, detail, account, folder, environment, input } = request;
  return (
    <view class="shrink-0 flex-col px-3 py-2 gap-1 rounded-xl bg-row">
      <view class="text-sm text-ink">{detail}</view>
      {action === "run" && (
        <view class="text-[13px] text-muted">
          {account && account !== "root" ? t("machines-review-account", { account }) : t("machines-review-administrator")}
        </view>
      )}
      {folder && <view class="text-[13px] text-muted">{t("machines-review-folder", { folder })}</view>}
      {environment?.map((variable) => <view class="text-[13px] text-muted">{variable}</view>)}
      {input && <view class="text-[13px] text-muted">{t("machines-review-input")}</view>}
    </view>
  );
}

function once(action: MachineRequest["action"]) {
  const allowed = t("machines-review-once");
  if (action === "write") return t("machines-review-replaces") + " " + allowed;
  if (action === "copy") return t("machines-review-copied") + " " + allowed;
  return allowed;
}

export function Review({ prompt }: { prompt: ReviewPrompt }) {
  const parent = prompt.launchers[0];
  const program = parent && ("program" in parent ? parent.program.split("/").pop() : parent.app);
  const requester = askingApp(prompt.launchers)?.name ?? program ?? "";
  const answer = (approved: boolean) => post("answer", { approved, requester });
  const machine = prompt.kind === "machine";
  const choices = [
    { label: machine ? t("machines-review-decline") : t("changes-decline"), pick: () => answer(false) },
    { label: machine ? t("machines-review-approve") : t("changes-approve"), pick: () => answer(true) },
  ];
  if (machine) {
    return (
      <Dialog
        icon="computer"
        size="roomy"
        title={t(questions[prompt.action], { requester: requester || t("machines-review-program"), machine: prompt.machine })}
        description={once(prompt.action)}
        choices={choices}
      >
        {prompt.detail && <List><MachineDetail request={prompt} /></List>}
      </Dialog>
    );
  }
  const count = prompt.rows.length;
  const request = requester ? t("changes-asked-by", { requester, count }) : t("changes-asked", { count });
  return (
    <Dialog
      icon="preferences-system"
      size="roomy"
      title={t("changes-title", { count })}
      description={prompt.administrator ? request + " " + t("changes-administrator") : request}
      choices={choices}
    >
      <List>{prompt.rows.map((change) => <Setting change={change} />)}</List>
    </Dialog>
  );
}
